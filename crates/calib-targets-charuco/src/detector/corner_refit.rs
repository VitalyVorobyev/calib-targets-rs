//! Homography-based corner validation for ChArUco detection.
//!
//! After the chessboard grid corners have been mapped to ChArUco IDs, this
//! module validates each corner's pixel position against a board-to-image
//! homography estimated from all inlier marker corners.  A corner that deviates
//! by more than a relative threshold from the homography-predicted position is
//! identified as a false positive (typically a marker-interior corner picked up
//! by ChESS), and is corrected by running a local ChESS re-detection centred on
//! the homography-predicted seed.
//!
//! ## Why a global homography instead of per-marker predictions
//!
//! The per-marker approach (using `corners_img` of adjacent decoded markers as
//! predictions) fails when ALL adjacent marker cells were decoded using the false
//! corner itself.  In that case every prediction equals the false position, the
//! self-contamination filter removes all of them, and the false corner is silently
//! kept.  This is the "dense self-contamination" failure mode.
//!
//! The global homography is estimated from ALL inlier marker corners (typically
//! 64–400+ correspondences on a large board).  A single false corner contributes
//! at most 2 wrong correspondences (from the ≤2 adjacent marker cells), which
//! are negligible outliers in the DLT fit.  The predicted seed is therefore
//! accurate even for corners near the false position.
//!
//! ## Pipeline stage
//!
//! ```text
//! map_charuco_corners() → [validate_and_fix_corners()] → CharucoDetection
//! ```
//!
//! ## Inputs
//!
//! - `TargetDetection` with ChArUco IDs assigned.
//! - `Vec<MarkerDetection>` – alignment inliers, each with `corners_img` populated.
//! - `CharucoBoard` for board geometry.
//! - `CharucoAlignment` to convert marker grid coords to board cell coords.
//! - Full-resolution `GrayImageView` for local re-detection.
//!
//! ## Failure modes
//!
//! - Fewer than 4 inlier markers → homography cannot be estimated → skip validation.
//! - Homography estimation fails numerically → skip validation.
//! - Re-detection finds no corner near the seed → corner discarded.

use crate::alignment::CharucoAlignment;
use crate::board::CharucoBoard;
use crate::detector::params::redetect_params;
use calib_targets_aruco::MarkerDetection;
use calib_targets_core::{
    estimate_homography_rect_to_img, DetectorConfig, GrayImageView, Homography, LabeledCorner,
    TargetDetection, TargetKind,
};
use chess_corners::{CornerDescriptor, Detector, Roi};
use nalgebra::Point2;

// ---------------------------------------------------------------------------
// Config
// ---------------------------------------------------------------------------

/// Configuration for the corner validation stage.
///
/// Groups the validation thresholds and the re-detection engine so that
/// `validate_and_fix_corners` stays within the argument-count limit.
pub(crate) struct CornerValidationConfig<'a> {
    /// Side length of one board square in pixels (used to scale thresholds).
    pub px_per_square: f32,
    /// Maximum allowed deviation from the homography-predicted position,
    /// expressed as a fraction of `px_per_square`.  Set to `f32::INFINITY`
    /// to disable validation entirely.
    pub threshold_rel: f32,
    /// Re-detection engine for suspected false corners, shared with the
    /// grid-smoothness stage (see [`Redetector`]).
    pub redetector: &'a mut Redetector,
}

/// Local corner re-detection engine, built once per detect call.
///
/// Wraps a ROI detector that localizes like the front end (see
/// [`redetect_params`]) and is threaded as `&mut` so its scratch buffers are
/// reused across corners and both validation stages.
pub(crate) struct Redetector {
    detector: Detector,
}

impl Redetector {
    /// `front_end` is the config the frame's corners were detected with, which
    /// [`CharucoDetector::new`](crate::CharucoDetector::new) has validated.
    pub(crate) fn new(front_end: &DetectorConfig) -> Self {
        Self {
            detector: Detector::new(redetect_params(front_end))
                .expect("the refiner of a validated config is valid"),
        }
    }

    /// The [`Self::strongest`] corner, or `None` if it lies farther than
    /// `max_offset_px` from `seed`.
    ///
    /// The window has to be wider than `max_offset_px` to reach a corner the
    /// front end mislocated, so its strongest response can be another feature
    /// (a marker-bit saddle, a neighbouring edge) several pixels from the
    /// seed. The offset bound keeps such a feature from standing in for the
    /// corner. It is the check itself, not a localizer's fit rejection, that
    /// makes this hold for every localizer.
    pub(crate) fn strongest_within(
        &mut self,
        image: &GrayImageView<'_>,
        seed: Point2<f32>,
        roi_half_px: i32,
        max_offset_px: f32,
    ) -> Option<CornerDescriptor> {
        self.strongest(image, seed, roi_half_px).filter(|c| {
            let (dx, dy) = (c.x - seed.x, c.y - seed.y);
            dx * dx + dy * dy <= max_offset_px * max_offset_px
        })
    }

    /// Run a local ChESS detection in a window centred on `seed`.
    ///
    /// Drives the facade's ROI detector
    /// ([`Detector::detect_u8_roi`]) over a window of half-width `roi_half_px`
    /// around `seed`, clamped to the image bounds. The detector reports corners
    /// already in the full-image pixel frame. Returns the strongest corner
    /// within `roi_half_px` of the seed.
    pub(crate) fn strongest(
        &mut self,
        image: &GrayImageView<'_>,
        seed: Point2<f32>,
        roi_half_px: i32,
    ) -> Option<CornerDescriptor> {
        // Compute ROI in integer image coords, clamped to image bounds.
        let x0 = ((seed.x as i32) - roi_half_px).max(0) as usize;
        let y0 = ((seed.y as i32) - roi_half_px).max(0) as usize;
        let x1 = ((seed.x as i32) + roi_half_px + 1).min(image.width as i32) as usize;
        let y1 = ((seed.y as i32) + roi_half_px + 1).min(image.height as i32) as usize;

        if x1 <= x0 || y1 <= y0 {
            return None;
        }

        let roi = Roi::new(x0, y0, x1, y1)?;
        // The only error is an image buffer of the wrong length: no corner found.
        let corners = self
            .detector
            .detect_u8_roi(image.data, image.width as u32, image.height as u32, roi)
            .ok()?;

        let max_dist2 = (roi_half_px as f32) * (roi_half_px as f32);
        corners
            .into_iter()
            .filter(|c| {
                let dx = c.x - seed.x;
                let dy = c.y - seed.y;
                dx * dx + dy * dy <= max_dist2
            })
            .max_by(|a, b| {
                a.response
                    .partial_cmp(&b.response)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Grid-corner offsets matching `corners_img` indices from `build_marker_cells`.
///
/// `corners_img = [p(gc0_x, gc0_y), p(gc0_x+1, gc0_y), p(gc0_x+1, gc0_y+1), p(gc0_x, gc0_y+1)]`
const GRID_CORNER_OFFSETS: [(i32, i32); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];

/// Recover the grid-frame cell TL coordinate (`gc0`) from `marker.gc` and
/// `marker.rotation`.
///
/// In `build_detection` (`calib-targets-aruco` `scan/mod.rs`) the marker's `gc` is offset from the cell TL
/// by the marker's rotation within the cell:
///
/// ```text
/// rotation 0 → gc = gc0           (TL)
/// rotation 1 → gc = gc0 + (1, 0)  (TR)
/// rotation 2 → gc = gc0 + (1, 1)  (BR)
/// rotation 3 → gc = gc0 + (0, 1)  (BL)
/// ```
///
/// Inverting: `gc0 = gc - rotation_offset`.
#[inline]
fn recover_gc0(marker: &MarkerDetection) -> (i32, i32) {
    match marker.rotation {
        1 => (marker.gc.u - 1, marker.gc.v),
        2 => (marker.gc.u - 1, marker.gc.v - 1),
        3 => (marker.gc.u, marker.gc.v - 1),
        _ => (marker.gc.u, marker.gc.v), // rotation 0 or unexpected
    }
}

/// Collect `(board_corner, image_corner)` correspondences from all inlier markers.
///
/// Returns two parallel vectors suitable for passing to
/// `estimate_homography_rect_to_img`:
/// - `board_pts[k]`: board-space position of corner k, in the same integer
///   coordinate system as `board.charuco_corner_id_from_board_corner`.
/// - `image_pts[k]`: image-space position of that same corner, from
///   `marker.corners_img`.
///
/// For each inlier marker:
/// 1. Recover `gc0` (cell TL in grid space) from `marker.gc` and `marker.rotation`.
/// 2. Map each of the 4 grid corners through `alignment.map()` to get the
///    board-frame corner position `(bi, bj)`.
/// 3. Only include the corner if it corresponds to a valid ChArUco ID (i.e.,
///    the board corner is an inner corner, not a board-border corner).
fn collect_board_to_image_correspondences(
    board: &CharucoBoard,
    markers: &[MarkerDetection],
    alignment: &CharucoAlignment,
) -> (Vec<Point2<f32>>, Vec<Point2<f32>>) {
    let mut board_pts: Vec<Point2<f32>> = Vec::with_capacity(markers.len() * 4);
    let mut image_pts: Vec<Point2<f32>> = Vec::with_capacity(markers.len() * 4);

    for marker in markers {
        let corners_img = match &marker.corners_img {
            Some(c) => *c,
            None => continue,
        };

        let (gc0_x, gc0_y) = recover_gc0(marker);

        for (img_idx, &(di, dj)) in GRID_CORNER_OFFSETS.iter().enumerate() {
            let bc = alignment.map(gc0_x + di, gc0_y + dj);
            // Use charuco_object_xy for the board point so the coordinate
            // system matches corner.target_position used in the prediction.
            // Only inner corners (those with a ChArUco ID) are included.
            let Some(charuco_id) = board.charuco_corner_id_from_board_corner(bc.u, bc.v) else {
                continue;
            };
            let Some(board_pt) = board.charuco_object_xy(charuco_id) else {
                continue;
            };
            board_pts.push(board_pt);
            image_pts.push(corners_img[img_idx]);
        }
    }

    (board_pts, image_pts)
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

/// Validate ChArUco corners against a board-to-image homography estimated from
/// inlier marker corners, and replace any that are geometrically inconsistent.
///
/// # Algorithm
///
/// 1. Collect deduplicated `(board_corner, image_corner)` pairs from all
///    inlier markers and estimate a global homography `H_global: board → image`.
///    If fewer than 4 correspondences or estimation fails → skip validation.
/// 2. For each ChArUco corner with a known board position:
///    - Estimate a distortion-tolerant local homography from up to 16 nearest
///      unique marker corners in board space (excluding the tested corner
///      itself), falling back to `H_global` if ill-conditioned or too sparse.
///    - Predict `seed = H.apply(board_pos)` and compute per-corner local image
///      pitch (`local_pitch_at`). `threshold_px = threshold_rel * local_pitch`.
///    - `|corner - seed| ≤ threshold_px` → consistent, keep unchanged.
///    - `|corner - seed| > threshold_px` → suspect: leave slot `None` in
///      pass 1 so unresolved suspects cannot claim their own stale positions,
///      then re-detect locally in pass 2 using [`Redetector::strongest_within`].
pub(crate) fn validate_and_fix_corners(
    detection: TargetDetection,
    board: &CharucoBoard,
    markers: &[MarkerDetection],
    alignment: &CharucoAlignment,
    image: &GrayImageView<'_>,
    cfg: CornerValidationConfig<'_>,
) -> TargetDetection {
    // Fast path: validation disabled or no markers to consult.
    if cfg.threshold_rel.is_infinite() || markers.is_empty() {
        return detection;
    }

    let cell_size = board.spec().cell_size;
    let unique_corrs = collect_unique_board_correspondences(board, markers, alignment, cell_size);
    let (board_pts, image_pts): (Vec<_>, Vec<_>) = unique_corrs.iter().copied().unzip();

    let global_h = match estimate_homography_rect_to_img(&board_pts, &image_pts) {
        Some(h) => h,
        None => {
            // Not enough correspondences or degenerate configuration — skip.
            return detection;
        }
    };

    // Two passes, so that corners already consistent with the board — the ones
    // we trust — claim their positions before any re-detection runs. Slot
    // `None` marks a corner still to be resolved; the output keeps the input
    // order regardless of which pass filled a slot.
    let mut out: Vec<Option<LabeledCorner>> = Vec::with_capacity(detection.corners.len());
    // (output slot, original corner, predicted seed, local threshold_px, roi_half_px)
    let mut suspects: Vec<(usize, LabeledCorner, Point2<f32>, f32, i32)> = Vec::new();

    for corner in detection.corners {
        // Only validate corners that have a board position (via target_position
        // which encodes the board coordinate) and a ChArUco ID.  Corners
        // without an ID cannot be validated — keep as-is.
        let (Some(board_pos), true) = (corner.target_position, corner.id.is_some()) else {
            out.push(Some(corner));
            continue;
        };

        let (pred_h, seed) = predict_for_corner(board_pos, cell_size, &unique_corrs, &global_h);
        if !seed.x.is_finite() || !seed.y.is_finite() {
            out.push(Some(corner));
            continue;
        }
        let local_pitch = local_pitch_at(&pred_h, board_pos, seed, cell_size, cfg.px_per_square);
        let threshold_px = cfg.threshold_rel * local_pitch;
        let threshold_sq = threshold_px * threshold_px;

        let dx = corner.position.x - seed.x;
        let dy = corner.position.y - seed.y;
        if dx * dx + dy * dy <= threshold_sq {
            // Corner is geometrically consistent with the board homography.
            out.push(Some(corner));
            continue;
        }

        let roi_half_px = roi_half_px_at(&pred_h, board_pos, seed, cell_size, threshold_px);
        let slot = out.len();
        out.push(None);
        suspects.push((slot, corner, seed, threshold_px, roi_half_px));
    }

    for (slot, mut corner, seed, threshold_px, roi_half_px) in suspects {
        // The corner was flagged because it disagrees with the board, so its
        // replacement must agree: it passes the same consistency test as the
        // corners kept above (`threshold_px` from the seed).
        let Some(found) = cfg
            .redetector
            .strongest_within(image, seed, roi_half_px, threshold_px)
        else {
            // No consistent corner near the seed — leave slot `None` (discard).
            continue;
        };
        // Claim-once: a physical corner belongs to at most one board id. If the
        // re-detection lands on a corner another id already holds, this id has
        // no evidence of its own — drop it rather than duplicate the position.
        let position = Point2::new(found.x, found.y);
        let claimed = out.iter().enumerate().any(|(i, held)| {
            i != slot
                && held.as_ref().is_some_and(|c| {
                    (c.position - position).norm_squared() < CLAIM_EPS_PX * CLAIM_EPS_PX
                })
        });
        if !claimed {
            // The re-detection is the corner's measurement now. A stale score
            // would misrank this corner wherever duplicates are resolved by
            // score.
            corner.position = position;
            corner.score = found.response;
            out[slot] = Some(corner);
        }
    }

    TargetDetection::new(TargetKind::Charuco, out.into_iter().flatten().collect())
}

const LOCAL_HOMOGRAPHY_K: usize = 16;

fn collect_unique_board_correspondences(
    board: &CharucoBoard,
    markers: &[MarkerDetection],
    alignment: &CharucoAlignment,
    cell_size: f32,
) -> Vec<(Point2<f32>, Point2<f32>)> {
    let (board_pts, image_pts) = collect_board_to_image_correspondences(board, markers, alignment);
    let mut pairs: Vec<(Point2<f32>, Point2<f32>)> = board_pts.into_iter().zip(image_pts).collect();
    pairs.sort_by(|(ba, ia), (bb, ib)| {
        ba.x.total_cmp(&bb.x)
            .then_with(|| ba.y.total_cmp(&bb.y))
            .then_with(|| ia.x.total_cmp(&ib.x))
            .then_with(|| ia.y.total_cmp(&ib.y))
    });
    let eps_sq = (1e-3 * cell_size).powi(2);
    let mut unique: Vec<(Point2<f32>, Point2<f32>)> = Vec::with_capacity(pairs.len());
    for (b, im) in pairs {
        let dup = unique
            .iter()
            .rev()
            .take(8)
            .any(|(ub, _)| (*ub - b).norm_squared() <= eps_sq);
        if !dup {
            unique.push((b, im));
        }
    }
    unique
}

fn predict_for_corner(
    board_pos: Point2<f32>,
    cell_size: f32,
    unique_corrs: &[(Point2<f32>, Point2<f32>)],
    global_h: &Homography<f32>,
) -> (Homography<f32>, Point2<f32>) {
    let global_seed = global_h.apply(board_pos);
    let self_eps_sq = (0.1 * cell_size).powi(2);
    let mut nearest: Vec<(f32, usize)> = unique_corrs
        .iter()
        .enumerate()
        .filter_map(|(idx, (bp, _))| {
            let d2 = (*bp - board_pos).norm_squared();
            (d2 > self_eps_sq).then_some((d2, idx))
        })
        .collect();
    if nearest.len() < 4 {
        return (*global_h, global_seed);
    }
    nearest.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let take_n = nearest.len().min(LOCAL_HOMOGRAPHY_K);
    let mut local_b = Vec::with_capacity(take_n);
    let mut local_im = Vec::with_capacity(take_n);
    for &(_, idx) in &nearest[..take_n] {
        local_b.push(unique_corrs[idx].0);
        local_im.push(unique_corrs[idx].1);
    }
    if !has_non_collinear_triple(&local_b, cell_size) {
        return (*global_h, global_seed);
    }
    let Some(local_h) = estimate_homography_rect_to_img(&local_b, &local_im) else {
        return (*global_h, global_seed);
    };
    let local_seed = local_h.apply(board_pos);
    if !local_seed.x.is_finite() || !local_seed.y.is_finite() {
        return (*global_h, global_seed);
    }
    if global_seed.x.is_finite() && global_seed.y.is_finite() {
        let global_pitch = local_pitch_at(global_h, board_pos, global_seed, cell_size, 0.0);
        let local_pitch = local_pitch_at(&local_h, board_pos, local_seed, cell_size, 0.0);
        if global_pitch > 0.0
            && (!local_pitch.is_finite()
                || local_pitch <= 0.25 * global_pitch
                || local_pitch >= 4.0 * global_pitch
                || (local_seed - global_seed).norm() > 1.5 * global_pitch)
        {
            return (*global_h, global_seed);
        }
    }
    (local_h, local_seed)
}

fn has_non_collinear_triple(pts: &[Point2<f32>], cell_size: f32) -> bool {
    if pts.len() < 3 {
        return false;
    }
    let min_area2 = 0.25 * cell_size * cell_size;
    let p0 = pts[0];
    for (i, &p1) in pts.iter().enumerate().skip(1) {
        let v1 = p1 - p0;
        for &p2 in &pts[(i + 1)..] {
            let v2 = p2 - p0;
            if (v1.x * v2.y - v1.y * v2.x).abs() > min_area2 {
                return true;
            }
        }
    }
    false
}

/// Local image-space step lengths along the `+u` and `+v` board axes.
fn local_steps_at(
    homography: &Homography<f32>,
    board_pos: Point2<f32>,
    seed: Point2<f32>,
    cell_size: f32,
) -> (Option<f32>, Option<f32>) {
    let step_u = homography.apply(Point2::new(board_pos.x + cell_size, board_pos.y));
    let step_v = homography.apply(Point2::new(board_pos.x, board_pos.y + cell_size));
    let du = (step_u - seed).norm();
    let dv = (step_v - seed).norm();
    (
        (du.is_finite() && du > 0.0).then_some(du),
        (dv.is_finite() && dv > 0.0).then_some(dv),
    )
}

/// Per-corner local image pitch (geometric mean of the `+u`/`+v` board step
/// lengths in image pixels, falling back to `fallback_px`).
fn local_pitch_at(
    homography: &Homography<f32>,
    board_pos: Point2<f32>,
    seed: Point2<f32>,
    cell_size: f32,
    fallback_px: f32,
) -> f32 {
    match local_steps_at(homography, board_pos, seed, cell_size) {
        (Some(du), Some(dv)) => (du * dv).sqrt(),
        (Some(d), None) | (None, Some(d)) => d,
        (None, None) => fallback_px,
    }
}

/// Two re-detected corners closer than this are the same physical corner.
///
/// Sub-pixel refinement of one corner from two different ROI origins can differ
/// in the last fractional bits, so exact equality would miss the collision this
/// guards against; a corner pitch is never anywhere near this small, so no two
/// genuinely distinct board corners can fall inside it.
const CLAIM_EPS_PX: f32 = 0.5;

/// Half-width of the re-detection window around `seed`, in pixels.
///
/// The window must not be able to reach a neighbouring board corner, so it is
/// capped at half the shortest cell pitch **as predicted at this corner**: step
/// the board position by one cell along each axis, push both through the same
/// homography, and take the shorter of the two — an obliquely viewed board is
/// then bounded by its foreshortened direction, which is where neighbouring
/// corners are closest together in the image.
///
/// Within that cap the window is the historical `3 x threshold`, floored at
/// 8 px so a tiny predicted pitch cannot shrink it below the corner detector's
/// own support. When the cap and the floor conflict the floor wins and the
/// windows may overlap again — the claim-once rule in the caller is what makes
/// that safe.
fn roi_half_px_at(
    homography: &Homography<f32>,
    board_pos: Point2<f32>,
    seed: Point2<f32>,
    cell_size: f32,
    threshold_px: f32,
) -> i32 {
    let min_pitch = match local_steps_at(homography, board_pos, seed, cell_size) {
        (Some(du), Some(dv)) => Some(du.min(dv)),
        (Some(d), None) | (None, Some(d)) => Some(d),
        (None, None) => None,
    };
    let cap = min_pitch.map_or(f32::INFINITY, |p| 0.5 * p);
    (threshold_px * 3.0).round().max(8.0).min(cap) as i32
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// A synthetic X-junction centred on `(cx, cy)` (pixel centres at
    /// integers), smoothed over about a pixel.
    fn x_junction(size: usize, cx: f32, cy: f32) -> Vec<u8> {
        let mut data = vec![0u8; size * size];
        for y in 0..size {
            for x in 0..size {
                let (u, v) = (x as f32 - cx, y as f32 - cy);
                let s = (u.tanh() * v.tanh()).clamp(-1.0, 1.0);
                data[y * size + x] = (128.0 + 100.0 * s).round() as u8;
            }
        }
        data
    }

    #[test]
    fn strongest_within_finds_the_corner() {
        let data = x_junction(64, 31.3, 32.6);
        let image = GrayImageView {
            data: &data,
            width: 64,
            height: 64,
        };
        let mut redetector = Redetector::new(&calib_targets_core::default_chess_config());
        let seed = Point2::new(35.0, 32.0);
        let found = redetector
            .strongest_within(&image, seed, 12, 6.0)
            .expect("the corner lies within the bound");
        let error = (found.x - 31.3).hypot(found.y - 32.6);
        assert!(error < 0.3, "re-detected at ({}, {})", found.x, found.y);
    }

    #[test]
    fn strongest_within_rejects_a_corner_beyond_the_offset_bound() {
        let data = x_junction(64, 31.3, 32.6);
        let image = GrayImageView {
            data: &data,
            width: 64,
            height: 64,
        };
        let front_end = calib_targets_core::default_chess_config();
        let mut redetector = Redetector::new(&front_end);
        // The window (12 px) reaches the corner, 6 px from the seed; the
        // consistency bound (4 px) does not.
        let seed = Point2::new(37.3, 32.6);
        assert!(redetector.strongest_within(&image, seed, 12, 4.0).is_none());
        assert!(redetector.strongest(&image, seed, 12).is_some());
    }

    #[test]
    fn recover_gc0_rotation_0() {
        use calib_targets_aruco::MarkerDetection;
        use calib_targets_core::Coord;
        use nalgebra::Point2;

        let marker = MarkerDetection::new(0, Coord::new(3, 5), 0, 0, 0, [Point2::new(0.0, 0.0); 4])
            .with_scores(1.0, 1.0);
        assert_eq!(recover_gc0(&marker), (3, 5));
    }

    #[test]
    fn recover_gc0_rotation_1() {
        use calib_targets_aruco::MarkerDetection;
        use calib_targets_core::Coord;
        use nalgebra::Point2;

        // gc = gc0 + (1, 0) for rotation 1, so gc0 = gc - (1, 0)
        let marker = MarkerDetection::new(0, Coord::new(4, 5), 1, 0, 0, [Point2::new(0.0, 0.0); 4])
            .with_scores(1.0, 1.0);
        assert_eq!(recover_gc0(&marker), (3, 5));
    }

    #[test]
    fn recover_gc0_rotation_2() {
        use calib_targets_aruco::MarkerDetection;
        use calib_targets_core::Coord;
        use nalgebra::Point2;

        let marker = MarkerDetection::new(0, Coord::new(4, 6), 2, 0, 0, [Point2::new(0.0, 0.0); 4])
            .with_scores(1.0, 1.0);
        assert_eq!(recover_gc0(&marker), (3, 5));
    }

    #[test]
    fn recover_gc0_rotation_3() {
        use calib_targets_aruco::MarkerDetection;
        use calib_targets_core::Coord;
        use nalgebra::Point2;

        let marker = MarkerDetection::new(0, Coord::new(3, 6), 3, 0, 0, [Point2::new(0.0, 0.0); 4])
            .with_scores(1.0, 1.0);
        assert_eq!(recover_gc0(&marker), (3, 5));
    }

    #[test]
    fn suspect_slot_is_not_retained_when_redetect_fails_and_local_pitch_scales() {
        use crate::board::{CharucoBoardSpec, MarkerLayout};
        use calib_targets_aruco::builtins;
        use calib_targets_core::{Coord, GridTransform};

        // 4x4 ChArUco board with cell_size = 1.0; local pixel scale = 40 px/cell
        // (distinct from px_per_square = 200.0 so local pitch governs).
        let board = CharucoBoard::new(
            CharucoBoardSpec::new(4, 4, 1.0, 0.75, builtins::DICT_4X4_50)
                .with_marker_layout(MarkerLayout::OpenCvCharuco),
        )
        .expect("board");
        let scale = 40.0_f32;
        let offset = Point2::new(50.0, 50.0);
        let to_img = |bi: i32, bj: i32| {
            Point2::new(offset.x + bi as f32 * scale, offset.y + bj as f32 * scale)
        };

        let alignment = CharucoAlignment {
            alignment: GridTransform::IDENTITY.with_translation([0, 0]),
            marker_inliers: Vec::new(),
        };

        let mut markers = Vec::new();
        for (id, mc) in board.iter_marker_positions() {
            let corners_img = [
                to_img(mc.u, mc.v),
                to_img(mc.u + 1, mc.v),
                to_img(mc.u + 1, mc.v + 1),
                to_img(mc.u, mc.v + 1),
            ];
            markers.push(
                MarkerDetection::new(id, mc, 0, 0, 0, corners_img)
                    .with_scores(1.0, 1.0)
                    .with_corners_img(corners_img),
            );
        }

        // Suspect corner 0 at board_pos=(1,1) displaced by 8 px (> 0.08 * 40 = 3.2 px,
        // even though it would have passed global 0.08 * 200 = 16 px!).
        // Corner 1 at board_pos=(2,1) is displaced by 2 px (<= 3.2 px, survives).
        let mut corners = Vec::new();
        for bj in 1..4 {
            for bi in 1..4 {
                let cid = board
                    .charuco_corner_id_from_board_corner(bi, bj)
                    .expect("inner");
                let bpos = board.charuco_object_xy(cid).expect("xy");
                let mut pos = to_img(bi, bj);
                if cid == 0 {
                    pos.x += 8.0;
                } else if cid == 1 {
                    pos.x += 2.0;
                }
                corners.push(
                    LabeledCorner::new(pos, 100.0)
                        .with_id(cid)
                        .with_grid(Coord::new(bi, bj))
                        .with_target_position(bpos),
                );
            }
        }
        let detection = TargetDetection::new(TargetKind::Charuco, corners);
        let blank = vec![128u8; 400 * 400];
        let view = GrayImageView {
            data: &blank,
            width: 400,
            height: 400,
        };
        let front_end = calib_targets_core::default_chess_config();
        let mut redetector = Redetector::new(&front_end);
        let fixed = validate_and_fix_corners(
            detection,
            &board,
            &markers,
            &alignment,
            &view,
            CornerValidationConfig {
                px_per_square: 200.0,
                threshold_rel: 0.08,
                redetector: &mut redetector,
            },
        );
        assert!(fixed.corners.iter().all(|c| c.id != Some(0)));
        assert!(fixed.corners.iter().any(|c| c.id == Some(1)));
    }
}
