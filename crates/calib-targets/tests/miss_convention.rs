//! `DetectError::is_not_found` separates a miss (no identifiable board) from a
//! misuse (a bad image, board spec or parameters). The Python and WASM
//! bindings turn the first into `None` / `null` and raise on the second, so
//! the split is pinned here at its source.

use calib_targets::aruco::builtins::builtin_dictionary;
use calib_targets::charuco::{CharucoBoardSpec, CharucoParams};
use calib_targets::chessboard::ChessboardParams;
use calib_targets::core::GrayImageView;
use calib_targets::detect::{self, DetectError};
use calib_targets::marker::MarkerBoardParams;
use calib_targets::puzzleboard::{
    PuzzleBoardParams, PuzzleBoardSpec, PuzzlePoleParams, PuzzlePoleSpec,
};

const BLANK_W: usize = 320;
const BLANK_H: usize = 240;

fn blank_pixels() -> Vec<u8> {
    vec![128; BLANK_W * BLANK_H]
}

fn blank_view(pixels: &[u8]) -> GrayImageView<'_> {
    GrayImageView {
        width: BLANK_W,
        height: BLANK_H,
        data: pixels,
    }
}

fn charuco_board() -> CharucoBoardSpec {
    let dict = builtin_dictionary("DICT_4X4_50").expect("builtin dictionary");
    CharucoBoardSpec::new(5, 7, 20.0, 0.75, dict)
}

#[test]
fn a_blank_image_is_a_miss_for_every_detector() {
    let pixels = blank_pixels();
    let img = blank_view(&pixels);
    let chess = detect::default_chess_config();
    let errors: Vec<DetectError> = vec![
        detect::detect_chessboard(&img, &chess, &ChessboardParams::default()).unwrap_err(),
        detect::detect_charuco(&img, &CharucoParams::for_board(charuco_board())).unwrap_err(),
        detect::detect_puzzleboard(
            &img,
            &PuzzleBoardParams::for_board(PuzzleBoardSpec::new(10, 10, 12.0).expect("spec")),
        )
        .unwrap_err(),
    ];
    for err in errors {
        assert!(err.is_not_found(), "{err} should be a miss");
    }
}

#[test]
fn an_invalid_board_spec_is_a_misuse() {
    // A marker needs a black ring around its payload.
    let pixels = blank_pixels();
    let params = CharucoParams::for_board(charuco_board().with_border_bits(0));
    let err = detect::detect_charuco(&blank_view(&pixels), &params).unwrap_err();
    assert!(!err.is_not_found(), "{err} should be a misuse");
}

#[test]
fn a_malformed_image_buffer_is_a_misuse() {
    let err = detect::gray_view_from_slice(4, 4, &[0; 3]).unwrap_err();
    assert!(!err.is_not_found(), "{err} should be a misuse");
}

#[test]
fn an_invalid_corner_config_is_a_misuse_for_every_detector() {
    let pixels = blank_pixels();
    let img = blank_view(&pixels);
    let default = detect::default_chess_config();
    let radius = default.with_refiner(detect::SaddlePoint::new(0));
    for (chess, cause) in [
        (radius, "radius"),
        (default.without_orientation(), "orientation"),
    ] {
        let chessboard = ChessboardParams::default();

        let mut charuco = CharucoParams::for_board(charuco_board());
        charuco.chess = chess;
        let mut puzzleboard =
            PuzzleBoardParams::for_board(PuzzleBoardSpec::new(10, 10, 12.0).expect("spec"));
        puzzleboard.chess = chess;
        let mut puzzlepole =
            PuzzlePoleParams::for_pole(PuzzlePoleSpec::new(24, 12, 20.0).expect("spec"));
        puzzlepole.chess = chess;
        let mut marker = MarkerBoardParams::default();
        marker.chess = chess;

        let errors: Vec<DetectError> = vec![
            detect::detect_chessboard(&img, &chess, &chessboard).unwrap_err(),
            detect::detect_chessboard_all(&img, &chess, &chessboard).unwrap_err(),
            detect::detect_chessboard_best(&img, &chess, std::slice::from_ref(&chessboard))
                .unwrap_err(),
            detect::detect_charuco(&img, &charuco).unwrap_err(),
            // No corner pass here, but the refiner places the re-detected corners.
            detect::detect_charuco_with_corners(&img, &[], &charuco).unwrap_err(),
            detect::detect_charuco_best(&img, std::slice::from_ref(&charuco)).unwrap_err(),
            detect::detect_puzzleboard(&img, &puzzleboard).unwrap_err(),
            detect::detect_puzzleboard_best(&img, std::slice::from_ref(&puzzleboard)).unwrap_err(),
            detect::detect_puzzlepole(&img, &puzzlepole).unwrap_err(),
            detect::detect_puzzlepole_best(&img, std::slice::from_ref(&puzzlepole)).unwrap_err(),
            detect::detect_marker_board(&img, &marker).unwrap_err(),
            detect::detect_marker_board_best(&img, std::slice::from_ref(&marker)).unwrap_err(),
        ];
        for err in errors {
            assert!(!err.is_not_found(), "{err} should be a misuse");
            assert!(err.to_string().contains(cause), "{err} names the cause");
        }
    }

    // Corners alone do not need axes.
    assert!(!detect::detect_corners(&img, &radius)
        .unwrap_err()
        .is_not_found());
    assert!(detect::detect_corners(&img, &default.without_orientation()).is_ok());
}
