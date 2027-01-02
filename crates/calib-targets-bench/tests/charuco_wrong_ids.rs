//! The ChArUco detector never returns a wrong corner id on small squares.
//!
//! On squares of 8 to 14 pixels the grid often breaks into fragments with a
//! marker or two, and plain black squares pass for markers with few white bits.
//! If the matcher accepts such a fragment on too little evidence, it puts it
//! anywhere on the board, and every corner gets a wrong id. Each board here is
//! rendered with the ground-truth renderer and detected with the corner search
//! at full and at double resolution, and every returned corner is compared with
//! where its id truly lies. Every fourth image shows something else than the
//! configured board, where any returned corner is wrong.
//!
//! `cargo test` runs two boards that must decode and a few on which accepting
//! any placement with more evidence than one chance match gives wrong ids. The
//! sweep belongs to the gates for label-moving changes:
//!
//! ```bash
//! cargo test -p calib-targets-bench --release --test charuco_wrong_ids -- --ignored
//! ```

use calib_targets::aruco::resolve_dictionary;
use calib_targets::charuco::{CharucoBoardSpec, CharucoDetector, CharucoParams};
use calib_targets::core::GrayImageView;
use calib_targets::printable::{
    board_primitives, CharucoTargetSpec, ChessboardTargetSpec, TargetSpec,
};
use calib_targets_bench::accuracy::render::{integrate, Camera, Pose, RenderSpec, Rendered, Scene};
use chess_corners::UpscaleConfig;
use nalgebra::{Point2, Translation2};

const SQUARE_MM: f64 = 10.0;
/// Rows, columns, marker size relative to the square, dictionary.
const BOARDS: [(u32, u32, f64, &str); 4] = [
    (24, 17, 0.75, "DICT_4X4_250"),
    (22, 22, 0.75, "DICT_4X4_1000"),
    (30, 30, 0.8, "DICT_4X4_1000"),
    (12, 9, 0.75, "DICT_6X6_250"),
];
const IMAGE: [usize; 2] = [480, 400];

struct Tally {
    decoded: usize,
    wrong: Vec<String>,
}

/// Render board number `i` and detect it at full and double resolution.
fn run(i: usize, tally: &mut Tally) {
    // The k-th parameter of this board, spread evenly over [0, 1) as `i` runs.
    let u = |k: usize| (i as f64 * [2.0f64, 3.0, 5.0, 7.0, 11.0, 13.0][k].sqrt()).fract();
    let (rows, cols, marker, dictionary) = BOARDS[i % 4];
    let dict = |name| resolve_dictionary(name).expect("builtin dictionary");
    let charuco = |name| {
        TargetSpec::Charuco(CharucoTargetSpec::new(
            rows,
            cols,
            SQUARE_MM,
            marker,
            dict(name),
        ))
    };
    let (shown, target) = match i / 4 % 8 {
        3 => ("other dictionary", charuco("DICT_APRILTAG_36h11")),
        7 => (
            "chessboard",
            TargetSpec::Chessboard(ChessboardTargetSpec::new(rows - 1, cols - 1, SQUARE_MM)),
        ),
        _ => ("board", charuco(dictionary)),
    };

    let (w, h) = target.board_size_mm().expect("valid board");
    let primitives = board_primitives(&target).expect("valid board");
    let pose = Pose {
        cell_px: 8.0 + 6.0 * u(0),
        square_mm: SQUARE_MM,
        rotation_deg: 360.0 * u(1),
        tilt_deg: 40.0 * u(2),
        k1: 0.0,
    };
    // A window of fixed size somewhere on the board.
    let (mut camera, size) = Camera::looking_at(w, h, &pose, 0.0);
    let shift =
        |k: usize, axis: usize| (0.2 + 0.6 * u(k)) * size[axis] as f64 - 0.5 * IMAGE[axis] as f64;
    camera.h = Translation2::new(-shift(3, 0), -shift(4, 1)).to_homogeneous() * camera.h;
    camera.h_inv = camera.h.try_inverse().expect("invertible");
    let spec = RenderSpec {
        supersample: 3,
        blur_sigma_px: 0.5 + 1.3 * u(5),
        noise_sigma: [1.0, 3.0, 6.0][i % 3],
        black: 40.0,
        white: 200.0,
        jitter_seed: i as u64,
        noise_seed: i as u64,
    };
    let scene = Scene::new(&primitives, w, h, SQUARE_MM);
    let image = integrate(&scene, &camera, IMAGE, &spec).expose(&spec);
    let view = GrayImageView {
        width: image.width,
        height: image.height,
        data: &image.pixels,
    };

    let board = CharucoBoardSpec::new(
        rows,
        cols,
        SQUARE_MM as f32,
        marker as f32,
        dict(dictionary),
    );
    for (search, upscale) in [
        ("full", UpscaleConfig::Disabled),
        ("double", UpscaleConfig::Fixed(2)),
    ] {
        let mut params = CharucoParams::for_board(board);
        params.chess.upscale = upscale;
        let detector = CharucoDetector::new(params).expect("valid board");
        let Ok(detection) = detector.detect(&view) else {
            continue;
        };
        tally.decoded += 1;
        let wrong = detection.corners.iter().filter(|c| {
            let at = |dx, dy| {
                let p = c.target_position;
                Rendered::truth(
                    &camera,
                    Point2::new(f64::from(p.x) + dx, f64::from(p.y) + dy),
                )
            };
            let truth = at(0.0, 0.0);
            let square = [at(SQUARE_MM, 0.0), at(0.0, SQUARE_MM)].map(|p| (p - truth).norm());
            shown != "board" || (c.position.cast() - truth).norm() > 0.5 * square[0].min(square[1])
        });
        let (wrong, returned) = (wrong.count(), detection.corners.len());
        if wrong > 0 {
            tally.wrong.push(format!(
                "board {i} ({dictionary}, shown: {shown}), {search} resolution: {wrong} of {returned}"
            ));
        }
    }
}

fn check(boards: impl IntoIterator<Item = usize>, min_decoded: usize) {
    let mut tally = Tally {
        decoded: 0,
        wrong: Vec::new(),
    };
    boards.into_iter().for_each(|i| run(i, &mut tally));
    println!("{} detections, wrong: {:#?}", tally.decoded, tally.wrong);
    assert!(
        tally.wrong.is_empty(),
        "wrong corner ids: {:#?}",
        tally.wrong
    );
    assert!(
        tally.decoded >= min_decoded,
        "only {} detections",
        tally.decoded
    );
}

#[test]
fn fragments_get_no_wrong_id() {
    check([48, 53, 97, 117, 167, 236, 493], 2);
}

#[test]
#[ignore = "renders a few hundred boards; see the module docs"]
fn sweep_returns_no_wrong_id() {
    check(0..600, 90);
}
