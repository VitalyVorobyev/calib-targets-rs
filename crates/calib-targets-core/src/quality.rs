//! Per-frame detection quality: how well the corners agree with their grid
//! neighbours.

use std::collections::HashMap;

use projective_grid::Coord;
use serde::{Deserialize, Serialize};

use crate::LabeledCorner;

/// The eight grid neighbours of a corner, as `(du, dv)` offsets.
const RING: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// A corner's neighbourhood must hold at least this many of its eight grid
/// neighbours for the leave-one-out prediction. Any six of the ring surround
/// the corner (only a whole missing side — three in a row — leaves five), so
/// the prediction is an interpolation, never an extrapolation, and the
/// 8-parameter fit has at least four redundant equations.
pub const MIN_LOCAL_NEIGHBOURS: usize = 6;

/// How well one detection's corners agree with their grid neighbours.
///
/// Each interior corner is predicted from its neighbours alone, the corner
/// itself left out, as the intersection of the image lines through its opposite
/// neighbours (row, column, both diagonals), which a local homography maps
/// exactly. The residual is the distance between the two.
///
/// It shows error that differs between a corner and its neighbours: the scatter
/// of the corner positions, plus the lens distortion that bends a grid line over
/// two cells (a few hundredths of a pixel at moderate distortion). Errors that a
/// whole view shares, such as the lens model, the printed target or defocus, move
/// neighbouring corners together and do not show. Use it to compare frames taken
/// with the same setup, not as a pass/fail test; nothing in the detector gates
/// on it.
///
/// The prediction needs a planar target. On a curved one (a PuzzlePole) the
/// curvature would dominate the residual, so its detections report the
/// [`Default`], nothing measured.
///
/// Every detector fills this in. `#[non_exhaustive]`: build one with
/// [`DetectionQuality::from_corners`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DetectionQuality {
    /// Number of corners with a complete enough neighbourhood for the
    /// leave-one-out prediction: a grid label and at least six of the eight
    /// grid neighbours delivered. `0` when the check was not run (a
    /// non-planar target).
    #[serde(default)]
    pub local_residual_count: usize,
    /// RMS length of the leave-one-out residual (observed minus predicted
    /// position) over those corners, px. It contains the prediction's own
    /// error as well as the corner's: with eight neighbours as precise as the
    /// corner, the prediction adds a quarter of the corner's variance, so the
    /// residual is about 12 % longer than the corner's error alone.
    /// `None` when no corner qualifies.
    #[serde(default)]
    pub local_residual_rms_px: Option<f32>,
}

impl DetectionQuality {
    /// Measure a detection's corner set.
    ///
    /// Only corners with a [`grid`](LabeledCorner::grid) label take part, and a
    /// corner's neighbours are the corners whose labels differ by at most one in
    /// each coordinate. If two corners share a label, the later one is used.
    pub fn from_corners(corners: &[LabeledCorner]) -> Self {
        let index = GridIndex::new(corners);
        let mut count = 0usize;
        let mut sum_sq = 0.0f64;
        // Iterate the slice, so the result does not depend on any map order; a
        // label shared by two corners is checked once, for the corner the index
        // resolves it to.
        for (idx, corner) in corners.iter().enumerate() {
            let Some(grid) = corner.grid else { continue };
            if index.get(grid.u, grid.v) != Some(idx) {
                continue;
            }
            let ring =
                RING.map(|(du, dv)| index.get(grid.u + du, grid.v + dv).map(|n| &corners[n]));
            if ring.iter().flatten().count() < MIN_LOCAL_NEIGHBOURS {
                continue;
            }
            let Some([x, y]) = predict_from_ring(&ring) else {
                continue;
            };
            let rx = f64::from(corner.position.x) - x;
            let ry = f64::from(corner.position.y) - y;
            count += 1;
            sum_sq += rx * rx + ry * ry;
        }
        Self {
            local_residual_count: count,
            local_residual_rms_px: (count > 0).then(|| (sum_sq / count as f64).sqrt() as f32),
        }
    }
}

/// Label → corner-index lookup: a dense array over the labels' bounding box
/// (the usual case — a detection's labels are contiguous), or a hash map when
/// that box would be mostly empty. A label shared by two corners resolves to
/// the later one.
enum GridIndex {
    Dense {
        u0: i32,
        v0: i32,
        width: i32,
        height: i32,
        cells: Vec<u32>,
    },
    Sparse(HashMap<Coord, u32>),
}

const EMPTY: u32 = u32::MAX;

impl GridIndex {
    fn new(corners: &[LabeledCorner]) -> Self {
        let labelled = || {
            corners
                .iter()
                .enumerate()
                .filter_map(|(i, c)| Some((c.grid?, i as u32)))
        };
        let (mut lo, mut hi) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
        let mut n = 0usize;
        for (g, _) in labelled() {
            lo = (lo.0.min(g.u), lo.1.min(g.v));
            hi = (hi.0.max(g.u), hi.1.max(g.v));
            n += 1;
        }
        if n == 0 {
            return Self::Sparse(HashMap::new());
        }
        let width = i64::from(hi.0) - i64::from(lo.0) + 1;
        let height = i64::from(hi.1) - i64::from(lo.1) + 1;
        let area = width * height;
        if area > 4 * n as i64 + 1024 {
            return Self::Sparse(labelled().collect());
        }
        let (width, height) = (width as i32, height as i32);
        let mut cells = vec![EMPTY; area as usize];
        for (g, i) in labelled() {
            cells[((g.v - lo.1) * width + (g.u - lo.0)) as usize] = i;
        }
        Self::Dense {
            u0: lo.0,
            v0: lo.1,
            width,
            height,
            cells,
        }
    }

    fn get(&self, u: i32, v: i32) -> Option<usize> {
        match self {
            Self::Dense {
                u0,
                v0,
                width,
                height,
                cells,
            } => {
                let (du, dv) = (u - u0, v - v0);
                if du < 0 || dv < 0 || du >= *width || dv >= *height {
                    return None;
                }
                let i = cells[(dv * width + du) as usize];
                (i != EMPTY).then_some(i as usize)
            }
            Self::Sparse(map) => map.get(&Coord::new(u, v)).map(|&i| i as usize),
        }
    }
}

/// Predict a corner's image position from its ring of grid neighbours (slots in
/// [`RING`] order, so slot `7 − k` is the neighbour opposite slot `k`).
///
/// A homography preserves collinearity, so the corner lies on the image line
/// through every pair of opposite neighbours — its row, its column and both
/// diagonals. The prediction is the least-squares intersection of those lines
/// (perpendicular distances): exact under any perspective, as a local
/// homography fit would be. Any six of the eight neighbours keep at least two
/// opposite pairs, two distinct directions, so the intersection is always
/// defined. An explicit 8-parameter homography fit predicts the same point on
/// exact data at about four times the cost (measured), for little precision:
/// with a full ring of equally precise neighbours its prediction variance is
/// 5/22 of a corner's, the intersection's 1/4.
fn predict_from_ring(ring: &[Option<&LabeledCorner>; 8]) -> Option<[f64; 2]> {
    let pos = |c: &LabeledCorner| (f64::from(c.position.x), f64::from(c.position.y));
    let (mut a00, mut a01, mut a11, mut r0, mut r1) = (0.0f64, 0.0, 0.0, 0.0, 0.0);
    // Up to four lines, one per opposite pair.
    for k in 0..4 {
        let (Some(a), Some(b)) = (ring[k], ring[7 - k]) else {
            continue;
        };
        let (a, b) = (pos(a), pos(b));
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let len = ex.hypot(ey);
        if !(len.is_finite() && len > 0.0) {
            return None;
        }
        let n = (-ey / len, ex / len);
        let c = n.0 * a.0 + n.1 * a.1;
        a00 += n.0 * n.0;
        a01 += n.0 * n.1;
        a11 += n.1 * n.1;
        r0 += n.0 * c;
        r1 += n.1 * c;
    }
    let det = a00 * a11 - a01 * a01;
    // Two distinct directions through one point: det ≥ sin²(angle) ≫ 0.
    if !(det.is_finite() && det > 1e-6 * (a00 + a11).powi(2)) {
        return None;
    }
    let inv = [a11 / det, -a01 / det, a00 / det]; // A⁻¹ = [[0, 1], [1, 2]]
    let x = inv[0] * r0 + inv[1] * r1;
    let y = inv[1] * r0 + inv[2] * r1;
    (x.is_finite() && y.is_finite()).then_some([x, y])
}

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra::Point2;

    /// A tiny deterministic Gaussian source (Box–Muller over a 64-bit LCG),
    /// so the tests need no RNG dependency.
    struct Gauss(u64);
    impl Gauss {
        fn uniform(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
        }
        fn next(&mut self) -> f64 {
            let (u1, u2) = (self.uniform(), self.uniform());
            (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
        }
    }

    /// A `cols × rows` grid seen through a mild perspective, each corner
    /// displaced by Gaussian noise of `sigma` px per axis.
    fn noisy_grid(cols: i32, rows: i32, sigma: f64, seed: u64) -> Vec<LabeledCorner> {
        let mut rng = Gauss(seed);
        let mut out = Vec::new();
        for v in 0..rows {
            for u in 0..cols {
                let (gu, gv) = (f64::from(u), f64::from(v));
                let w = 1.0 + 0.004 * gu - 0.003 * gv;
                let x = (40.0 + 21.0 * gu + 3.0 * gv) / w + sigma * rng.next();
                let y = (30.0 - 2.0 * gu + 19.0 * gv) / w + sigma * rng.next();
                out.push(
                    LabeledCorner::new(Point2::new(x as f32, y as f32), 1.0)
                        .with_grid(Coord::new(u, v)),
                );
            }
        }
        out
    }

    #[test]
    fn exact_projective_grid_has_no_residual() {
        let corners = noisy_grid(9, 7, 0.0, 1);
        let q = DetectionQuality::from_corners(&corners);
        // Interior corners: 7 × 5. Edge corners have five neighbours.
        assert_eq!(q.local_residual_count, 35);
        assert!(q.local_residual_rms_px.unwrap() < 1e-3);
    }

    /// The prediction's own error is part of the residual: with a full ring of
    /// equally precise neighbours it adds a quarter of the corner's variance
    /// (four lines, each through two points at its midpoint).
    #[test]
    fn residual_rms_includes_the_prediction_error() {
        let mut rms = Vec::new();
        for seed in 0..20 {
            let corners = noisy_grid(14, 12, 0.1, seed);
            rms.push(
                DetectionQuality::from_corners(&corners)
                    .local_residual_rms_px
                    .unwrap(),
            );
        }
        let mean = rms.iter().sum::<f32>() / rms.len() as f32;
        // Per axis 0.1 px, two axes: |e| RMS = 0.141, times √(1 + 1/4).
        let expected = 0.1 * 2f32.sqrt() * (1.0f32 + 0.25).sqrt();
        assert!(
            (mean / expected - 1.0).abs() < 0.04,
            "rms {mean} vs {expected}"
        );
    }

    /// Two copies of a grid far apart in label space take the sparse index
    /// and measure exactly what each copy does alone.
    #[test]
    fn sparse_labels_match_dense() {
        let one = noisy_grid(7, 6, 0.05, 4);
        let mut two = one.clone();
        for c in &one {
            let g = c.grid.unwrap();
            two.push(c.clone().with_grid(Coord::new(g.u + 100_000, g.v - 7)));
        }
        let q1 = DetectionQuality::from_corners(&one);
        let q2 = DetectionQuality::from_corners(&two);
        assert!(matches!(GridIndex::new(&two), GridIndex::Sparse(_)));
        assert_eq!(q2.local_residual_count, 2 * q1.local_residual_count);
        assert_eq!(q2.local_residual_rms_px, q1.local_residual_rms_px);
    }

    #[test]
    fn empty_and_tiny_sets() {
        let q = DetectionQuality::from_corners(&[]);
        assert_eq!(q, DetectionQuality::default());
        let q = DetectionQuality::from_corners(&noisy_grid(2, 2, 0.0, 0));
        assert_eq!(q.local_residual_count, 0);
        assert_eq!(q.local_residual_rms_px, None);
    }
}
