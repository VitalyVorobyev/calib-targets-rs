//! Shared output types for detection and consistency tasks.
//!
//! The detection surface is pinned to `f32`; see [`crate::feature`] for
//! the rationale.

use std::collections::HashMap;

use nalgebra::{Point2, Projective2};

use crate::lattice::rebase::rebase_slice_to_origin;
use crate::lattice::{Coord, GridDimensions, LatticeKind};

/// One labelled grid feature in a solved grid.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct GridEntry {
    /// Lattice coordinate assigned to this feature.
    pub coord: Coord,
    /// Caller-owned feature source index.
    pub source_index: usize,
    /// Image-frame pixel-center position.
    pub image_position: Point2<f32>,
    /// Reprojection residual in image pixels, when a fit was computed.
    pub residual_px: Option<f32>,
}

impl GridEntry {
    /// Construct a labelled grid entry.
    pub fn new(
        coord: Coord,
        source_index: usize,
        image_position: Point2<f32>,
        residual_px: Option<f32>,
    ) -> Self {
        Self {
            coord,
            source_index,
            image_position,
            residual_px,
        }
    }
}

/// A labelled grid component.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LabelledGrid {
    /// Lattice family of this grid.
    lattice: LatticeKind,
    /// Labelled feature entries.
    entries: Vec<GridEntry>,
    /// Inclusive coordinate bounding box, if the grid is non-empty.
    bbox: Option<(Coord, Coord)>,
    /// Optional known dimensions supplied by the caller.
    dimensions: Option<GridDimensions>,
}

impl LabelledGrid {
    /// Construct a labelled grid.
    pub(crate) fn new(
        lattice: LatticeKind,
        entries: Vec<GridEntry>,
        dimensions: Option<GridDimensions>,
    ) -> Self {
        let bbox = bbox_for_entries(&entries);
        Self {
            lattice,
            entries,
            bbox,
            dimensions,
        }
    }

    /// Lattice family represented by this grid.
    pub fn lattice(&self) -> LatticeKind {
        self.lattice
    }

    /// Canonically ordered labelled feature entries.
    pub fn entries(&self) -> &[GridEntry] {
        &self.entries
    }

    pub(crate) fn into_entries(self) -> Vec<GridEntry> {
        self.entries
    }

    /// Inclusive coordinate bounding box.
    pub fn bbox(&self) -> Option<(Coord, Coord)> {
        self.bbox
    }

    /// Caller-supplied maximum feature-position dimensions, in the canonical frame.
    ///
    /// For a square-lattice detection these are oriented to the returned
    /// labelling (`width` along `u`, `height` along `v`), which may be the
    /// transpose of the caller's order; see [`GridDimensions`].
    pub fn dimensions(&self) -> Option<GridDimensions> {
        self.dimensions
    }

    pub(crate) fn normalized_square_entries(entries: Vec<GridEntry>) -> Vec<GridEntry> {
        let mut grid = LabelledGrid::new(LatticeKind::Square, entries, None);
        grid.normalize();
        grid.into_entries()
    }

    /// Linear-scan lookup of the labelled entry with the given source index.
    pub fn find(&self, source_index: usize) -> Option<&GridEntry> {
        self.entries.iter().find(|e| e.source_index == source_index)
    }

    /// Normalize the labelled grid in place to the canonical output frame.
    ///
    /// Three steps, in order:
    ///
    /// 1. **Rebase** the coordinate bounding-box minimum to `(0, 0)`, so every
    ///    `coord` is non-negative (the hard non-negative-label invariant for
    ///    overlay / calibration consumers).
    /// 2. **Canonicalize orientation** so the first lattice axis (`u`) points
    ///    roughly `+x` (right) and the second (`v`) roughly `+y` (down) in image
    ///    pixels. The grid finder assigns `(u, v)` from its internal axis-slot
    ///    convention, which has no relation to image orientation; without this
    ///    step `(0, 0)` can land anywhere on the detected grid. The decision is
    ///    driven by [`GridEntry::image_position`] (averaged step vectors over all
    ///    adjacent labelled pairs); positions are never modified, only labels are
    ///    permuted / sign-flipped. When this step transposes the two axes, any
    ///    caller-supplied [`dimensions`](LabelledGrid::dimensions) have their
    ///    `width`/`height` swapped too, so they stay aligned with the new axes.
    /// 3. **Sort** entries by `(v, u)` for a stable output order, and recompute
    ///    [`bbox`](LabelledGrid::bbox).
    ///
    /// This is the single source of truth for grid-result normalization: target
    /// detectors call it instead of re-implementing rebase / canonicalize / sort
    /// at their output stage. It operates only on the labelled grid, so any
    /// [`LatticeFit`] computed against the *pre*-normalization labels is no
    /// longer valid afterwards — normalize before fitting, or refit.
    pub(crate) fn normalize(&mut self) {
        rebase_slice_to_origin(&mut self.entries, |e| &mut e.coord);
        let swapped = canonicalize_to_image_axes(&mut self.entries);
        if swapped {
            // The `u` ↔ `v` transpose must carry to caller-supplied dimensions,
            // or `dimensions` would describe the pre-swap axes while `entries`
            // and `bbox` describe the new ones.
            if let Some(dims) = self.dimensions.as_mut() {
                std::mem::swap(&mut dims.width, &mut dims.height);
            }
        }
        self.entries.sort_by_key(|e| (e.coord.v, e.coord.u));
        self.bbox = bbox_for_entries(&self.entries);
    }
}

/// Residual summary in image pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResidualSummary {
    /// Number of residuals included in the summary.
    pub count: usize,
    /// Mean residual in pixels.
    pub mean_px: f32,
    /// Maximum residual in pixels.
    pub max_px: f32,
}

impl ResidualSummary {
    /// Construct a residual summary.
    pub fn new(count: usize, mean_px: f32, max_px: f32) -> Self {
        Self {
            count,
            mean_px,
            max_px,
        }
    }
}

/// Fitted lattice-to-image transform plus residual summary.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LatticeFit {
    /// Projective mapping from model-plane lattice coordinates to image pixels.
    pub model_to_image: Projective2<f32>,
    /// Residual summary in image pixels.
    pub residuals: ResidualSummary,
}

impl LatticeFit {
    /// Construct a lattice fit.
    pub fn new(model_to_image: Projective2<f32>, residuals: ResidualSummary) -> Self {
        Self {
            model_to_image,
            residuals,
        }
    }
}

/// Reason why an observed feature did not pass a task gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RejectionReason {
    /// Reprojection residual exceeded the configured threshold.
    ResidualTooHigh,
    /// Feature was never labelled by the detection pipeline (e.g. noise
    /// outside the recovered lattice support).
    Unlabelled,
    /// Feature was labelled by the topological pass but dropped by the
    /// post-build validation stage (line collinearity, local-H residual,
    /// or edge-length band).
    ValidationDropped,
}

/// Rejected feature record.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct RejectedFeature {
    /// Caller-owned source index.
    pub source_index: usize,
    /// Coordinate associated with the rejection, if one was proposed.
    pub coord: Option<Coord>,
    /// Residual in image pixels, if available.
    pub residual_px: Option<f32>,
    /// Rejection reason.
    pub reason: RejectionReason,
}

impl RejectedFeature {
    /// Construct a rejected-feature record.
    pub fn new(
        source_index: usize,
        coord: Option<Coord>,
        residual_px: Option<f32>,
        reason: RejectionReason,
    ) -> Self {
        Self {
            source_index,
            coord,
            residual_px,
            reason,
        }
    }
}

/// Successful grid detection.
///
/// A successful value always contains a finite projective fit. Rejected input
/// features and intermediate hypotheses belong to the diagnostics channel.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GridDetection {
    grid: LabelledGrid,
    fit: LatticeFit,
}

impl GridDetection {
    pub(crate) fn new(grid: LabelledGrid, fit: LatticeFit) -> Self {
        Self { grid, fit }
    }

    /// Canonical labelled grid.
    pub fn grid(&self) -> &LabelledGrid {
        &self.grid
    }

    /// Mandatory model-to-image projective fit.
    pub fn fit(&self) -> &LatticeFit {
        &self.fit
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GridSolution {
    pub(crate) detection: GridDetection,
    pub(crate) rejected: Vec<RejectedFeature>,
}

impl GridSolution {
    pub(crate) fn new(grid: LabelledGrid, fit: LatticeFit, rejected: Vec<RejectedFeature>) -> Self {
        Self {
            detection: GridDetection::new(grid, fit),
            rejected,
        }
    }
}

/// Report returned by coordinate-hypothesis consistency checks.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConsistencyReport {
    /// `true` when all residuals satisfy the configured threshold.
    passed: bool,
    grid: LabelledGrid,
    fit: LatticeFit,
    rejected: Vec<RejectedFeature>,
}

impl ConsistencyReport {
    /// Construct a consistency report.
    pub(crate) fn new(
        passed: bool,
        grid: LabelledGrid,
        fit: LatticeFit,
        rejected: Vec<RejectedFeature>,
    ) -> Self {
        Self {
            passed,
            grid,
            fit,
            rejected,
        }
    }

    /// Whether every hypothesis satisfied the configured residual gate.
    pub fn passed(&self) -> bool {
        self.passed
    }

    /// Labelled hypotheses and per-entry residuals.
    pub fn grid(&self) -> &LabelledGrid {
        &self.grid
    }

    /// Model-to-image projective fit over all hypotheses.
    pub fn fit(&self) -> &LatticeFit {
        &self.fit
    }

    /// Hypotheses that exceeded the residual threshold.
    pub fn rejected(&self) -> &[RejectedFeature] {
        &self.rejected
    }

    /// Convenience accessor for the maximum residual in pixels from the fitted lattice,
    /// when one was computed.
    pub fn max_residual_px(&self) -> f32 {
        self.fit.residuals.max_px
    }
}

/// Permute / sign-flip the lattice axes so `+u` points roughly `+x` and `+v`
/// roughly `+y` in image pixels, keeping labels non-negative. Uses only
/// [`GridEntry::image_position`]; positions are unchanged.
///
/// The mean `+u` and `+v` step vectors are accumulated over adjacent labelled
/// pairs in a deterministic coordinate order (sorted keys), so the `f32` sums do
/// not depend on map iteration order — the swap / flip decision is a function of
/// signs and magnitude comparisons that is robust to ULP-level summation
/// differences.
/// Canonicalize entry labels to the image-axis frame, returning `true` when the
/// two lattice axes were transposed (`u` ↔ `v`). Callers that hold an axis-keyed
/// side value (e.g. [`GridDimensions`]) must apply the same transpose when this
/// returns `true`; sign flips alone (return `false`) keep the axis assignment.
fn canonicalize_to_image_axes(entries: &mut [GridEntry]) -> bool {
    if entries.len() < 2 {
        return false;
    }
    let pos_by_uv: HashMap<(i32, i32), (f32, f32)> = entries
        .iter()
        .map(|e| {
            (
                (e.coord.u, e.coord.v),
                (e.image_position.x, e.image_position.y),
            )
        })
        .collect();

    let mut keys: Vec<(i32, i32)> = pos_by_uv.keys().copied().collect();
    keys.sort_unstable();
    let mut vu_sum = (0.0_f32, 0.0_f32);
    let mut vv_sum = (0.0_f32, 0.0_f32);
    let mut vu_n = 0u32;
    let mut vv_n = 0u32;
    for &(u, v) in &keys {
        let (x, y) = pos_by_uv[&(u, v)];
        if let Some(&(xn, yn)) = pos_by_uv.get(&(u + 1, v)) {
            vu_sum.0 += xn - x;
            vu_sum.1 += yn - y;
            vu_n += 1;
        }
        if let Some(&(xn, yn)) = pos_by_uv.get(&(u, v + 1)) {
            vv_sum.0 += xn - x;
            vv_sum.1 += yn - y;
            vv_n += 1;
        }
    }
    if vu_n == 0 || vv_n == 0 {
        return false;
    }
    let vu = (vu_sum.0 / vu_n as f32, vu_sum.1 / vu_n as f32);
    let vv = (vv_sum.0 / vv_n as f32, vv_sum.1 / vv_n as f32);

    let (swap, flip_u, flip_v) = choose_image_axis_transform(vu, vv);

    if !swap && !flip_u && !flip_v {
        return false;
    }

    // Post-swap extents, so the sign flip stays within the non-negative domain.
    let mut umax = i32::MIN;
    let mut vmax = i32::MIN;
    for e in entries.iter() {
        let (nu, nv) = if swap {
            (e.coord.v, e.coord.u)
        } else {
            (e.coord.u, e.coord.v)
        };
        umax = umax.max(nu);
        vmax = vmax.max(nv);
    }

    for e in entries.iter_mut() {
        let (mut nu, mut nv) = if swap {
            (e.coord.v, e.coord.u)
        } else {
            (e.coord.u, e.coord.v)
        };
        if flip_u {
            nu = umax - nu;
        }
        if flip_v {
            nv = vmax - nv;
        }
        e.coord.u = nu;
        e.coord.v = nv;
    }

    swap
}

/// Pick the axis transpose / sign flips `(swap, flip_u, flip_v)` that map the
/// mean lattice steps `vu`, `vv` to image `+x` / `+y`.
///
/// The output must be right-handed (`det([u', v']) > 0` in y-down image
/// coordinates, i.e. `+u` then `+v` turn clockwise on screen, the way `i`
/// right / `j` down does): a physical board is always seen from its front, so
/// a reflected labelling would mirror it and break rotation-only (C4) decoders
/// downstream.
///
/// The primary rule makes the axis with the larger `|x|` horizontal and then
/// fixes each axis's sign. That keeps the labelling of every ordinary view
/// stable, but under strong shear it can produce a reflection. In that case the
/// right-handed transform maximising `cos∠(u', +x) + cos∠(v', +y)` is used
/// instead (ties keep the earlier candidate, identity first, so the choice is
/// deterministic). A degenerate (collinear) step pair has no handedness and
/// keeps the primary rule.
fn choose_image_axis_transform(vu: (f32, f32), vv: (f32, f32)) -> (bool, bool, bool) {
    let swap = vu.0.abs() < vv.0.abs();
    let (new_vu, new_vv) = if swap { (vv, vu) } else { (vu, vv) };
    let flip_u = new_vu.0 < 0.0;
    let flip_v = new_vv.1 < 0.0;
    let sign = |flip: bool| if flip { -1.0 } else { 1.0 };
    let (ux, uy) = (sign(flip_u) * new_vu.0, sign(flip_u) * new_vu.1);
    let (vx, vy) = (sign(flip_v) * new_vv.0, sign(flip_v) * new_vv.1);
    let det_primary = ux * vy - uy * vx;
    let det_in = vu.0 * vv.1 - vu.1 * vv.0;
    if det_primary > 0.0 || det_in == 0.0 || !det_in.is_finite() {
        return (swap, flip_u, flip_v);
    }
    best_aligned_right_handed_transform(vu, vv)
}

/// The right-handed `(swap, flip_u, flip_v)` whose axes best align with image
/// `+x` / `+y` (see [`choose_image_axis_transform`]).
fn best_aligned_right_handed_transform(vu: (f32, f32), vv: (f32, f32)) -> (bool, bool, bool) {
    let unit = |p: (f32, f32)| {
        let n = p.0.hypot(p.1);
        if n > 0.0 && n.is_finite() {
            (p.0 / n, p.1 / n)
        } else {
            (0.0, 0.0)
        }
    };
    let (vu, vv) = (unit(vu), unit(vv));
    let det_in = vu.0 * vv.1 - vu.1 * vv.0;
    let mut best = (false, false, false);
    let mut best_score = f32::NEG_INFINITY;
    for swap in [false, true] {
        for flip_u in [false, true] {
            for flip_v in [false, true] {
                let (mut u, mut v) = if swap { (vv, vu) } else { (vu, vv) };
                if flip_u {
                    u = (-u.0, -u.1);
                }
                if flip_v {
                    v = (-v.0, -v.1);
                }
                // Swapping or a single flip each negate the determinant.
                let det_out = u.0 * v.1 - u.1 * v.0;
                if det_in != 0.0 && det_out <= 0.0 {
                    continue;
                }
                let score = u.0 + v.1;
                if score > best_score {
                    best_score = score;
                    best = (swap, flip_u, flip_v);
                }
            }
        }
    }
    best
}

fn bbox_for_entries(entries: &[GridEntry]) -> Option<(Coord, Coord)> {
    let first = entries.first()?;
    let mut min = first.coord;
    let mut max = first.coord;
    for entry in &entries[1..] {
        min.u = min.u.min(entry.coord.u);
        min.v = min.v.min(entry.coord.v);
        max.u = max.u.max(entry.coord.u);
        max.v = max.v.max(entry.coord.v);
    }
    Some((min, max))
}

#[cfg(test)]
mod tests {
    use nalgebra::{Point2, Projective2};

    use super::*;

    fn make_identity_fit() -> LatticeFit {
        LatticeFit::new(
            Projective2::identity(),
            ResidualSummary::new(1, 0.5_f32, 1.0_f32),
        )
    }

    #[test]
    fn consistency_report_exposes_mandatory_fit() {
        let grid = LabelledGrid::new(LatticeKind::Square, vec![], None);
        let fit = make_identity_fit();
        let report = ConsistencyReport::new(true, grid, fit, vec![]);
        assert_eq!(report.max_residual_px(), 1.0_f32);
    }

    #[test]
    fn labelled_grid_find_present_and_absent() {
        let entry = GridEntry::new(Coord::new(0, 0), 42, Point2::new(1.0_f32, 2.0), None);
        let grid = LabelledGrid::new(LatticeKind::Square, vec![entry], None);
        assert!(grid.find(42).is_some());
        assert!(grid.find(99).is_none());
    }

    fn mk_entry(u: i32, v: i32, x: f32, y: f32) -> GridEntry {
        GridEntry::new(Coord::new(u, v), 0, Point2::new(x, y), None)
    }

    fn coord_by_pos(grid: &LabelledGrid) -> HashMap<(i32, i32), (i32, i32)> {
        grid.entries
            .iter()
            .map(|e| {
                (
                    (e.image_position.x as i32, e.image_position.y as i32),
                    (e.coord.u, e.coord.v),
                )
            })
            .collect()
    }

    #[test]
    fn normalize_rebases_and_sorts_already_canonical() {
        // +u already points +x, +v already points +y; only an offset to remove.
        let entries = vec![
            mk_entry(3, 5, 10.0, 10.0),
            mk_entry(4, 5, 20.0, 10.0),
            mk_entry(3, 6, 10.0, 20.0),
            mk_entry(4, 6, 20.0, 20.0),
        ];
        let mut grid = LabelledGrid::new(LatticeKind::Square, entries, None);
        grid.normalize();
        let by_pos = coord_by_pos(&grid);
        assert_eq!(by_pos[&(10, 10)], (0, 0));
        assert_eq!(by_pos[&(20, 10)], (1, 0));
        assert_eq!(by_pos[&(10, 20)], (0, 1));
        assert_eq!(by_pos[&(20, 20)], (1, 1));
        assert_eq!(grid.bbox, Some((Coord::new(0, 0), Coord::new(1, 1))));
        // Stable (v, u) order.
        let order: Vec<(i32, i32)> = grid
            .entries
            .iter()
            .map(|e| (e.coord.u, e.coord.v))
            .collect();
        assert_eq!(order, vec![(0, 0), (1, 0), (0, 1), (1, 1)]);
    }

    #[test]
    fn normalize_canonicalizes_rotated_axes() {
        // Builder assigned +u along +y and +v along +x (a 90° rotation);
        // normalize must swap so +u ≈ +x and +v ≈ +y, putting (0, 0) at the
        // smallest (x, y) corner.
        let entries = vec![
            mk_entry(0, 0, 10.0, 10.0),
            mk_entry(0, 1, 20.0, 10.0),
            mk_entry(1, 0, 10.0, 20.0),
            mk_entry(1, 1, 20.0, 20.0),
        ];
        let mut grid = LabelledGrid::new(LatticeKind::Square, entries, None);
        grid.normalize();
        let by_pos = coord_by_pos(&grid);
        assert_eq!(
            by_pos[&(10, 10)],
            (0, 0),
            "(0,0) must land at smallest (x,y)"
        );
        assert_eq!(by_pos[&(20, 10)], (1, 0), "+u must point +x");
        assert_eq!(by_pos[&(10, 20)], (0, 1), "+v must point +y");
    }

    #[test]
    fn normalize_transposes_dimensions_on_axis_swap() {
        // Same 90°-rotated geometry as the test above (builder put +u along +y
        // and +v along +x), so normalize swaps u ↔ v. Caller-supplied
        // rectangular dimensions must transpose with the axes, or they would
        // describe the pre-swap frame while entries/bbox describe the new one.
        let entries = vec![
            mk_entry(0, 0, 10.0, 10.0),
            mk_entry(0, 1, 20.0, 10.0),
            mk_entry(1, 0, 10.0, 20.0),
            mk_entry(1, 1, 20.0, 20.0),
        ];
        let mut grid = LabelledGrid::new(
            LatticeKind::Square,
            entries,
            Some(GridDimensions::new(5, 3)),
        );
        grid.normalize();
        assert_eq!(
            grid.dimensions,
            Some(GridDimensions::new(3, 5)),
            "axis swap must transpose width/height"
        );
    }

    #[test]
    fn normalize_keeps_dimensions_when_axes_only_flip() {
        // +u along -x, +v along +y: a sign flip on u, NO transpose. Dimensions
        // must be left untouched.
        let entries = vec![
            mk_entry(0, 0, 20.0, 10.0),
            mk_entry(1, 0, 10.0, 10.0),
            mk_entry(0, 1, 20.0, 20.0),
            mk_entry(1, 1, 10.0, 20.0),
        ];
        let mut grid = LabelledGrid::new(
            LatticeKind::Square,
            entries,
            Some(GridDimensions::new(5, 3)),
        );
        grid.normalize();
        assert_eq!(
            grid.dimensions,
            Some(GridDimensions::new(5, 3)),
            "a sign flip without a transpose must not touch dimensions"
        );
    }

    #[test]
    fn consistency_report_exposes_rejections() {
        let rejected =
            RejectedFeature::new(5, None, Some(3.0_f32), RejectionReason::ResidualTooHigh);
        let grid = LabelledGrid::new(LatticeKind::Square, vec![], None);
        let report = ConsistencyReport::new(true, grid, make_identity_fit(), vec![rejected]);
        assert_eq!(report.rejected()[0].source_index, 5);
    }

    #[test]
    fn normalize_preserves_right_handedness_under_perspective_shear() {
        // Right-handed sheared axes where `|vu.x| < |vv.x|` triggers a swap:
        // vu = (5.0, 1.0), vv = (5.1, 8.6), det(vu, vv) = +37.9 > 0.
        // Without a handedness guard, swapping u <-> v without flipping one
        // axis produces det < 0 (a reflection outside C4).
        let entries = vec![
            mk_entry(0, 0, 100.0, 100.0),
            mk_entry(1, 0, 105.0, 101.0),
            mk_entry(0, 1, 105.1, 108.6),
            mk_entry(1, 1, 110.1, 109.6),
        ];
        let mut grid = LabelledGrid::new(LatticeKind::Square, entries, None);
        grid.normalize();
        let by_coord: HashMap<(i32, i32), Point2<f32>> = grid
            .entries()
            .iter()
            .map(|e| ((e.coord.u, e.coord.v), e.image_position))
            .collect();
        let o = by_coord[&(0, 0)];
        let du = by_coord[&(1, 0)] - o;
        let dv = by_coord[&(0, 1)] - o;
        let det = du.x * dv.y - du.y * dv.x;
        assert!(
            det > 0.0,
            "normalized square grid must be right-handed, got det={det}"
        );
        // The input is already right-handed with +u ≈ +x (11°) and +v ≈ +y
        // (59°), so canonicalization must keep it as is rather than transpose
        // and flip into a right-handed but mis-oriented frame.
        assert!(
            (du.x - 5.0).abs() < 1e-4 && (du.y - 1.0).abs() < 1e-4,
            "+u must stay the (5, 1) step, got {du:?}"
        );
        assert!(
            (dv.x - 5.1).abs() < 1e-4 && (dv.y - 8.6).abs() < 1e-4,
            "+v must stay the (5.1, 8.6) step, got {dv:?}"
        );
    }

    #[test]
    fn image_axis_transform_picks_best_aligned_right_handed_frame() {
        // Already canonical.
        assert_eq!(
            choose_image_axis_transform((1.0, 0.0), (0.0, 1.0)),
            (false, false, false)
        );
        // Lattice rotated 90° clockwise on screen: +u points down, +v left.
        // The right-handed fix is a transpose with +v flipped to point down.
        let (swap, flip_u, flip_v) = choose_image_axis_transform((0.0, 1.0), (-1.0, 0.0));
        assert!(swap);
        let (u, v) = ((-1.0_f32, 0.0_f32), (0.0_f32, 1.0_f32));
        let u = if flip_u { (-u.0, -u.1) } else { u };
        let v = if flip_v { (-v.0, -v.1) } else { v };
        assert_eq!((u, v), ((1.0, 0.0), (0.0, 1.0)));
        // A left-handed labelling (+v pointing up) is made right-handed by
        // flipping +v.
        assert_eq!(
            choose_image_axis_transform((1.0, 0.0), (0.0, -1.0)),
            (false, false, true)
        );
        // Sheared but right-handed input: keep it.
        assert_eq!(
            choose_image_axis_transform((5.0, 1.0), (5.1, 8.6)),
            (false, false, false)
        );
    }
}
