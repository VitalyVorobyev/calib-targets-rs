//! Diagnostics-channel detector WASM exports (`{ result, diagnostics }`).

use calib_targets_charuco::CharucoParams;
use calib_targets_chessboard::ChessCorner;
use calib_targets_marker::MarkerBoardParams;
use calib_targets_puzzleboard::{PuzzleBoardParams, PuzzlePoleParams};
use wasm_bindgen::prelude::*;

use crate::{apply_chess_cfg_override, diagnosis_to_js, from_js, gray_view};

// ---------------------------------------------------------------------------
// Diagnostics-channel detection
//
// Each `diagnose_*` runs the facade function of the same name and returns a
// `{ result, diagnostics }` JS object. `result` is the same payload the
// corresponding `detect_*` function returns; on a miss it is `null`.
// `diagnostics` mirrors the Rust diagnostics struct's `serde_json` shape and
// carries a looser stability promise than the result API. It yields evidence
// even on a miss. An invalid image, board spec or parameters throw, as in
// `detect_*`. See `typescript-extras.d.ts` for the object shapes.
// ---------------------------------------------------------------------------

/// Detect a ChArUco board and additionally return the diagnostics channel.
///
/// Returns a `{ result, diagnostics }` object. `result` is a
/// `CharucoDetection` (or `null` when detection fails);
/// `diagnostics` is the `CharucoDetectDiagnostics` payload — produced even
/// on a failed frame so callers can render the failure mode.
#[wasm_bindgen]
pub fn diagnose_charuco(
    width: u32,
    height: u32,
    pixels: &[u8],
    chess_cfg: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let mut charuco_params: CharucoParams = from_js(params)?;
    apply_chess_cfg_override(&mut charuco_params.chess, chess_cfg)?;

    diagnosis_to_js(calib_targets::detect::diagnose_charuco(
        &view,
        &charuco_params,
    ))
}

/// [`diagnose_charuco`] from a pre-detected corner cloud (see
/// [`detect_corners`](crate::detect_corners)). Of `params.chess` only the refiner is used: `corners`
/// is taken as given.
#[wasm_bindgen]
pub fn diagnose_charuco_with_corners(
    width: u32,
    height: u32,
    pixels: &[u8],
    corners: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let charuco_params: CharucoParams = from_js(params)?;
    let corners: Vec<ChessCorner> = from_js(corners)?;

    diagnosis_to_js(calib_targets::detect::diagnose_charuco_with_corners(
        &view,
        &corners,
        &charuco_params,
    ))
}

/// Detect a marker board and additionally return the diagnostics channel.
///
/// Returns a `{ result, diagnostics }` object. `result` is a
/// `MarkerBoardDetection` (or `null` when no board is found).
/// `diagnostics` is the `MarkerBoardDiagnostics` payload, produced even on a
/// failed detection (best-effort, so overlay tools can render the circle
/// hypotheses that *were* scored).
#[wasm_bindgen]
pub fn diagnose_marker_board(
    width: u32,
    height: u32,
    pixels: &[u8],
    chess_cfg: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let mut mb_params: MarkerBoardParams = from_js(params)?;
    apply_chess_cfg_override(&mut mb_params.chess, chess_cfg)?;

    diagnosis_to_js(calib_targets::detect::diagnose_marker_board(
        &view, &mb_params,
    ))
}

/// [`diagnose_marker_board`] from a pre-detected corner cloud (see
/// [`detect_corners`](crate::detect_corners)). `params.chess` is only validated: `corners`
/// is taken as given.
#[wasm_bindgen]
pub fn diagnose_marker_board_with_corners(
    width: u32,
    height: u32,
    pixels: &[u8],
    corners: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let mb_params: MarkerBoardParams = from_js(params)?;
    let corners: Vec<ChessCorner> = from_js(corners)?;

    diagnosis_to_js(calib_targets::detect::diagnose_marker_board_with_corners(
        &view, &corners, &mb_params,
    ))
}

/// Detect a PuzzleBoard and additionally return the diagnostics channel.
///
/// Returns a `{ result, diagnostics }` object. `result` is a
/// `PuzzleBoardDetection` (or `null` when detection fails);
/// `diagnostics` is the `PuzzleBoardDiagnostics` payload — produced even on
/// a failed decode so callers can render the sampled edge observations.
#[wasm_bindgen]
pub fn diagnose_puzzleboard(
    width: u32,
    height: u32,
    pixels: &[u8],
    chess_cfg: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let mut puzzle_params: PuzzleBoardParams = from_js(params)?;
    apply_chess_cfg_override(&mut puzzle_params.chess, chess_cfg)?;

    diagnosis_to_js(calib_targets::detect::diagnose_puzzleboard(
        &view,
        &puzzle_params,
    ))
}

/// [`diagnose_puzzleboard`] from a pre-detected corner cloud (see
/// [`detect_corners`](crate::detect_corners)). `params.chess` is only validated: `corners`
/// is taken as given.
#[wasm_bindgen]
pub fn diagnose_puzzleboard_with_corners(
    width: u32,
    height: u32,
    pixels: &[u8],
    corners: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let puzzle_params: PuzzleBoardParams = from_js(params)?;
    let corners: Vec<ChessCorner> = from_js(corners)?;

    diagnosis_to_js(calib_targets::detect::diagnose_puzzleboard_with_corners(
        &view,
        &corners,
        &puzzle_params,
    ))
}

/// Detect a PuzzlePole and additionally return the diagnostics channel.
#[wasm_bindgen]
pub fn diagnose_puzzlepole(
    width: u32,
    height: u32,
    pixels: &[u8],
    chess_cfg: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let mut pole_params: PuzzlePoleParams = from_js(params)?;
    apply_chess_cfg_override(&mut pole_params.chess, chess_cfg)?;

    diagnosis_to_js(calib_targets::detect::diagnose_puzzlepole(
        &view,
        &pole_params,
    ))
}

/// [`diagnose_puzzlepole`] from a pre-detected corner cloud (see
/// [`detect_corners`](crate::detect_corners)). `params.chess` is only validated: `corners`
/// is taken as given.
#[wasm_bindgen]
pub fn diagnose_puzzlepole_with_corners(
    width: u32,
    height: u32,
    pixels: &[u8],
    corners: JsValue,
    params: JsValue,
) -> Result<JsValue, JsError> {
    let view = gray_view(pixels, width, height)?;
    let pole_params: PuzzlePoleParams = from_js(params)?;
    let corners: Vec<ChessCorner> = from_js(corners)?;

    diagnosis_to_js(calib_targets::detect::diagnose_puzzlepole_with_corners(
        &view,
        &corners,
        &pole_params,
    ))
}
