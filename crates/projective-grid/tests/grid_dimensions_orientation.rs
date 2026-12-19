//! `GridDimensions` bound a square-lattice labelling up to the lattice's D4
//! symmetry (issue #159).
//!
//! From positions alone a square board's labelling is defined only up to a
//! rotation / reflection, so the caller's `width × height` cannot be tied to a
//! particular labelled axis. The bound accepts a component whose labelled span
//! fits `width × height` in either axis order, and the returned
//! `LabelledGrid::dimensions` are reported in the axis order of the returned
//! labelling. A component that fits neither order is still refused.

use nalgebra::Point2;
use projective_grid::{
    detect_grid, Coord, DetectionParams, DetectionRequest, Evidence, GridDetection, GridDimensions,
    GridError, LatticeKind, PointFeature,
};

/// 42 ring centres (image px) of a frontal 7 cols × 6 rows square lattice,
/// about 78.7 px apart, as detected on a blurred render (issue #159). Row-major
/// in image order, except that the last two points of the third row are
/// swapped, exactly as reported.
const ISSUE_159_POINTS: [[f32; 2]; 42] = [
    [23.54, 63.01],
    [102.41, 63.01],
    [181.03, 62.98],
    [259.90, 63.00],
    [338.58, 63.00],
    [417.35, 63.00],
    [496.02, 63.08],
    [23.58, 141.71],
    [102.35, 141.71],
    [181.11, 141.68],
    [259.88, 141.68],
    [338.54, 141.71],
    [417.37, 141.66],
    [496.09, 141.74],
    [23.60, 220.47],
    [102.40, 220.48],
    [181.11, 220.49],
    [259.85, 220.49],
    [338.59, 220.48],
    [496.01, 220.49],
    [417.37, 220.52],
    [23.61, 299.22],
    [102.34, 299.21],
    [181.11, 299.20],
    [259.88, 299.22],
    [338.57, 299.24],
    [417.33, 299.20],
    [496.05, 299.24],
    [23.58, 377.94],
    [102.37, 377.93],
    [181.05, 378.00],
    [259.89, 377.98],
    [338.56, 377.97],
    [417.35, 377.92],
    [496.01, 377.98],
    [23.59, 456.64],
    [102.42, 456.61],
    [181.09, 456.68],
    [259.89, 456.71],
    [338.54, 456.63],
    [417.33, 456.66],
    [496.06, 456.69],
];

fn issue_points() -> Vec<PointFeature> {
    ISSUE_159_POINTS
        .iter()
        .enumerate()
        .map(|(i, &[x, y])| PointFeature::new(i, Point2::new(x, y)))
        .collect()
}

/// Ideal frontal `cols × rows` lattice with the issue's pitch and origin.
fn ideal_points(cols: usize, rows: usize) -> Vec<PointFeature> {
    let mut out = Vec::with_capacity(cols * rows);
    for j in 0..rows {
        for i in 0..cols {
            out.push(PointFeature::new(
                out.len(),
                Point2::new(23.54 + 78.74 * i as f32, 63.0 + 78.74 * j as f32),
            ));
        }
    }
    out
}

fn detect(
    features: &[PointFeature],
    dimensions: GridDimensions,
) -> Result<GridDetection, GridError> {
    detect_grid(
        DetectionRequest::new(LatticeKind::Square, Evidence::Positions(features))
            .with_params(DetectionParams::new(5.0))
            .with_dimensions(dimensions),
    )
}

/// The frontal 7 × 6 board must come back fully labelled as 7 × 6 (`u` along
/// image `+x`), with `dimensions` reported in that same axis order.
fn assert_full_7x6(features: &[PointFeature], dimensions: GridDimensions) {
    let detection = detect(features, dimensions)
        .unwrap_or_else(|err| panic!("{dimensions:?} must admit the 7x6 board: {err:?}"));
    let grid = detection.grid();
    assert_eq!(grid.entries().len(), 42, "{dimensions:?}");
    assert_eq!(
        grid.bbox(),
        Some((Coord::new(0, 0), Coord::new(6, 5))),
        "{dimensions:?}"
    );
    assert_eq!(
        grid.dimensions(),
        Some(GridDimensions::new(7, 6)),
        "returned dimensions follow the returned labelling's axis order"
    );
    // Labels are the board's own: column index along +x, row index along +y.
    for entry in grid.entries() {
        let col = ((entry.image_position.x - 23.54) / 78.74).round() as i32;
        let row = ((entry.image_position.y - 63.0) / 78.74).round() as i32;
        assert_eq!(entry.coord, Coord::new(col, row), "{dimensions:?}");
    }
}

#[test]
fn issue_159_noisy_7x6_is_accepted_in_either_axis_order() {
    let features = issue_points();
    assert_full_7x6(&features, GridDimensions::new(7, 6));
    assert_full_7x6(&features, GridDimensions::new(6, 7));
}

#[test]
fn ideal_7x6_is_accepted_in_either_axis_order() {
    let features = ideal_points(7, 6);
    assert_full_7x6(&features, GridDimensions::new(7, 6));
    assert_full_7x6(&features, GridDimensions::new(6, 7));
}

#[test]
fn rotated_board_is_bounded_by_its_own_dimensions() {
    // The same physical 7 × 6 board viewed rolled by 90°: 6 columns, 7 rows in
    // the image. The board's `GridDimensions::new(7, 6)` must still admit it;
    // the returned labelling is 6 × 7 in image axes and `dimensions` follow it.
    let features = ideal_points(6, 7);
    for dimensions in [GridDimensions::new(7, 6), GridDimensions::new(6, 7)] {
        let detection = detect(&features, dimensions).expect("rotated board");
        let grid = detection.grid();
        assert_eq!(grid.entries().len(), 42);
        assert_eq!(grid.bbox(), Some((Coord::new(0, 0), Coord::new(5, 6))));
        assert_eq!(grid.dimensions(), Some(GridDimensions::new(6, 7)));
    }
}

#[test]
fn partial_view_keeps_the_caller_axis_order_when_both_fit() {
    // A 5 × 4 view fits a 7 × 6 bound in either order; the caller's order is
    // reported unchanged.
    let features = ideal_points(5, 4);
    let detection = detect(&features, GridDimensions::new(7, 6)).expect("partial view");
    assert_eq!(
        detection.grid().bbox(),
        Some((Coord::new(0, 0), Coord::new(4, 3)))
    );
    assert_eq!(
        detection.grid().dimensions(),
        Some(GridDimensions::new(7, 6))
    );

    // 7 × 4 fits 7 × 6 only in the caller's order …
    let features = ideal_points(7, 4);
    let detection = detect(&features, GridDimensions::new(7, 6)).expect("7x4 in 7x6");
    assert_eq!(
        detection.grid().dimensions(),
        Some(GridDimensions::new(7, 6))
    );
    // … and 6 × 7-ordered bounds are transposed to match the labelling.
    let detection = detect(&features, GridDimensions::new(6, 7)).expect("7x4 in 6x7");
    assert_eq!(
        detection.grid().dimensions(),
        Some(GridDimensions::new(7, 6))
    );
}

#[test]
fn wrong_sized_component_is_refused_in_both_axis_orders() {
    // Spans 8 along one axis: fits neither 7 × 6 nor 6 × 7.
    for features in [ideal_points(8, 6), ideal_points(6, 8)] {
        for dimensions in [GridDimensions::new(7, 6), GridDimensions::new(6, 7)] {
            assert!(
                matches!(
                    detect(&features, dimensions),
                    Err(GridError::DegenerateGeometry)
                ),
                "an 8-wide component must not fit {dimensions:?}"
            );
        }
    }
    // 7 × 7 fits each axis of 7 × 6 separately but not both at once.
    let features = ideal_points(7, 7);
    for dimensions in [GridDimensions::new(7, 6), GridDimensions::new(6, 7)] {
        assert!(
            matches!(
                detect(&features, dimensions),
                Err(GridError::DegenerateGeometry)
            ),
            "a 7x7 component must not fit {dimensions:?}"
        );
    }
}
