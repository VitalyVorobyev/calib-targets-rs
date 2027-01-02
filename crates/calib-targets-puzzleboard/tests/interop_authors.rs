//! Interoperability test against Stelldinger et al. reference images.
//!
//! # The author photos *are* renders of the map we ship
//!
//! Superseded on 2026-08-16 (was "Gap 20"): this file used to claim the author
//! example photos came from a different master-map revision, because most of
//! them do not decode here. That claim is false. The three full-resolution
//! frames (examples 4, 5, 6 — 4032 × 3024 phone photographs of a printed
//! board) decode against our shipped canonical map at **BER exactly 0.000**,
//! over 1500–2200 pixel-matched corners each, under the **identity** D4
//! element. A different map cannot produce a zero-error decode, and a
//! different axis / polarity / edge-family convention cannot produce the
//! identity transform. Map and convention are the authors'.
//!
//! The relation to the authors' own decoder is
//! `ref_master = our_master + (333, 333) (mod 501)` — the same constant on all
//! three frames, so it is a fixed indexing-origin convention difference, not a
//! decode disagreement. It matters only if you cross-reference raw master
//! indices with the reference implementation; for calibration any consistent
//! absolute labelling is equivalent.
//!
//! What the remaining seven frames show is a **recall** limit, not a map
//! mismatch, and it tracks resolution exactly: every frame that fails is
//! 640 × 480 or smaller, or is one of the heavily radially-distorted frames
//! guarded below. Examples 3 and 7 do not even yield enough interior edges to
//! reach the decoder.
//!
//! The canonical-map synthetic fixtures (`tests/synthetic_author_like.rs` +
//! `benches/synthetic_decode.rs`; see `docs/SYNTHETIC_AUTHOR_LIKE.md`) remain
//! the *public* decode regression, because `testdata/puzzleboard_reference/`
//! is a 53 MB local-only directory — every test here self-skips without it.
//!
//! For each `testdata/puzzleboard_reference/exampleN.png`, we:
//! 1. Load the reference oracle JSON (`exampleN.json`) produced by the authors'
//!    Python decoder (`PStelldinger/PuzzleBoard`, CC0 1.0).
//! 2. Run our detector with the default sweep params.
//! 3. If our detector succeeds, verify:
//!    (a) `bit_error_rate ≤ MAX_BER` — the decode is internally consistent.
//!    (b) For every corner both detectors find within `PIXEL_TOL` pixels, the
//!    mapping `our_master → ref_master` is consistent across ALL matched
//!    pairs (i.e., a single D4 transform + cyclic translation explains
//!    every pair). Exact equality is NOT required: when a PuzzleBoard is
//!    observed without any fixed physical landmark, both decoders can
//!    legitimately pick different equivalence classes for the grid
//!    `(0, 0)` anchor; the 8 D4 transforms × 501² translations all yield
//!    BER=0 on a sub-region, so either decoder can settle on any of them.
//!
//! NOTE on pixel-position matching: our ChESS-based corner detector and the
//! authors' Hessian-based detector are different algorithms with different
//! subpixel refinement. On low-resolution images they may detect completely
//! disjoint corner sets. A low match count does not fail the test.
//!
//! Pass criteria per decoded image:
//! - At least `MIN_DECODED_CORNERS` in our result.
//! - `bit_error_rate ≤ MAX_BER`.
//! - If at least 3 matched-pixel pairs exist, every pair satisfies the same
//!   `(our_row + ref_row, our_col + ref_col)` modulo 501 signature (up to the
//!   wrap-around ambiguity). More formally: for every pair `i`, there exist
//!   `(dr_i, dc_i, dr_ref_i, dc_ref_i)` deltas consistent with a single
//!   `(D4_transform, translation)` relation — we check the simpler signature
//!   `ref_master - our_master (mod 501)` is constant across pairs. This
//!   accepts the common 180°+translation ambiguity and still fails on genuine
//!   decode errors (inconsistent per-corner labellings).
//!
//! Images that fail to decode (our detector returns Err) are reported but not
//! failed — the reference images vary widely in scale and quality.

use calib_targets::detect::{self};
use calib_targets::puzzleboard::{PuzzleBoardParams, PuzzleBoardSpec};
use calib_targets_core::GRID_TRANSFORMS_D4;
// Imports used only by the `diagnostics`-gated `diag_example0_edge_bits` test.
#[cfg(feature = "diagnostics")]
use calib_targets::detect::{default_chess_config, detect_corners, gray_view};
#[cfg(feature = "diagnostics")]
use calib_targets::puzzleboard::PuzzleBoardDetector;
#[cfg(feature = "diagnostics")]
use calib_targets_puzzleboard::code_maps::{
    horizontal_edge_bit, vertical_edge_bit, EdgeOrientation,
};
use image::ImageReader;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Maximum pixel distance for matching our corners to reference corners.
const PIXEL_TOL: f32 = 3.0;
/// Maximum acceptable bit error rate for our decode to count as successful.
const MAX_BER: f32 = 0.40;
/// Minimum labelled corners from our detector for the image to count as decoded.
const MIN_DECODED_CORNERS: usize = 1;

fn testdata_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("CALIB_PUZZLE_REFERENCE_DATASET") {
        return PathBuf::from(custom);
    }
    let manifest = env!("CARGO_MANIFEST_DIR");
    let local = PathBuf::from(manifest)
        .join("..")
        .join("..")
        .join("testdata")
        .join("puzzleboard_reference");
    if local.exists() {
        return local;
    }
    PathBuf::from("/Users/vitalyvorobyev/vision/calib-targets-rs/testdata/puzzleboard_reference")
}

#[derive(Debug, Deserialize)]
struct RefCorner {
    pixel_x: f64,
    pixel_y: f64,
    master_row: i32,
    master_col: i32,
}

#[derive(Debug, Deserialize)]
struct RefJson {
    source_image: String,
    decoded_corners: Vec<RefCorner>,
}

fn load_ref_json(dir: &Path, index: usize) -> Option<RefJson> {
    let path = dir.join(format!("example{index}.json"));
    if !path.exists() {
        return None;
    }
    let text = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Returns `true` when the frame decoded *and* its labels are
/// cross-decoder consistent with the authors' oracle.
fn run_one_image(index: usize, dir: &Path) -> bool {
    let img_path = dir.join(format!("example{index}.png"));
    if !img_path.exists() {
        println!("example{index}: image not found, skipping");
        return false;
    }
    let ref_data = match load_ref_json(dir, index) {
        Some(d) => d,
        None => {
            println!("example{index}: reference JSON not found, skipping");
            return false;
        }
    };

    if ref_data.decoded_corners.is_empty() {
        println!(
            "example{index} ({}): reference has 0 corners, skipping",
            ref_data.source_image
        );
        return false;
    }

    let img = ImageReader::open(&img_path)
        .expect("open image")
        .decode()
        .expect("decode image")
        .to_luma8();

    // Use a permissive board spec. Real images have unknown grid size; we
    // use a large spec so the chessboard detector can assemble any sub-region.
    let board = PuzzleBoardSpec::new(20, 20, 5.0).expect("board spec");
    let sweep = PuzzleBoardParams::sweep_for_board(&board);

    let result = match detect::detect_puzzleboard_best(&detect::gray_view(&img), &sweep) {
        Ok(r) => r,
        Err(e) => {
            println!(
                "example{index} ({}): our detector failed ({}) — {} ref corners, skipping",
                ref_data.source_image,
                e,
                ref_data.decoded_corners.len()
            );
            return false;
        }
    };

    let our_corners = &result.corners;
    let ber = result.decode.bit_error_rate;

    // Criterion (a): internal consistency check.
    println!(
        "example{index} ({}): decoded {} corners, BER={:.3}",
        ref_data.source_image,
        our_corners.len(),
        ber
    );
    assert!(
        our_corners.len() >= MIN_DECODED_CORNERS,
        "example{index}: only {} corners (need at least {})",
        our_corners.len(),
        MIN_DECODED_CORNERS
    );
    assert!(
        ber <= MAX_BER,
        "example{index}: BER={ber:.3} exceeds threshold {MAX_BER:.3}"
    );

    // Criterion (b): check that the mapping our_master → ref_master is
    // consistent across ALL matched-pixel pairs. Grid-anchor ambiguity means
    // the two decoders can pick different D4+translation cosets; we only
    // require that every matched pair agrees on the SAME coset.
    //
    // The simpler signature we check: among all matched pairs, the pair
    // (our_row + ref_row mod 501, our_col + ref_col mod 501) should be
    // constant (covers the 180°+translation case, which is the common one
    // for square boards without a physical landmark). If the decoders picked
    // truly-different D4 orientations (not related by 180°), we fall back
    // on reporting it informationally.
    let mut pairs: Vec<(i32, i32, i32, i32)> = Vec::new();

    for lc in our_corners {
        let grid = lc.grid;
        let px = lc.position.x;
        let py = lc.position.y;

        let mut best_dist = f32::MAX;
        let mut best_ref: Option<&RefCorner> = None;
        for rc in &ref_data.decoded_corners {
            let dx = px - rc.pixel_x as f32;
            let dy = py - rc.pixel_y as f32;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < best_dist {
                best_dist = dist;
                best_ref = Some(rc);
            }
        }

        if best_dist > PIXEL_TOL {
            continue;
        }
        let rc = best_ref.unwrap();
        // grid.u = master_col, grid.v = master_row.
        pairs.push((grid.v, grid.u, rc.master_row, rc.master_col));
    }

    if pairs.len() < 3 {
        println!(
            "  pixel-matched pairs: {} (< 3, skipping cross-decoder consistency check)",
            pairs.len()
        );
        return false;
    }

    // Try every D4 transform and look for one where `ref - D4(our)` is
    // constant (mod 501) across all matched pairs.
    let mut found_transform: Option<(usize, i32, i32, i32, i32)> = None;
    for (ti, t) in GRID_TRANSFORMS_D4.iter().enumerate() {
        let matrix = t.matrix();
        let deltas: Vec<(i32, i32)> = pairs
            .iter()
            .map(|(or, oc, rr, rc)| {
                // D4(our) treats (row, col) as 2D: new_row = a*row + b*col, new_col = c*row + d*col.
                let nr = matrix[0][0] * or + matrix[0][1] * oc;
                let nc = matrix[1][0] * or + matrix[1][1] * oc;
                ((rr - nr).rem_euclid(501), (rc - nc).rem_euclid(501))
            })
            .collect();
        if deltas.iter().all(|d| d == &deltas[0]) {
            found_transform = Some((ti, matrix[0][0], matrix[0][1], matrix[1][0], matrix[1][1]));
            println!(
                "  pixel-matched pairs: {} — consistent under D4[{ti}] \
                 (a={}, b={}, c={}, d={}), offset=(row,col)={:?}",
                pairs.len(),
                matrix[0][0],
                matrix[0][1],
                matrix[1][0],
                matrix[1][1],
                deltas[0]
            );
            break;
        }
    }

    // A hard assertion, not a note. Both decoders read the same code off the
    // same photograph, so their absolute labels must differ by exactly one D4
    // element and one translation — anything else means our labelling drifted
    // from the reference implementation's, which is the one failure this file
    // exists to catch.
    if found_transform.is_none() {
        for (or, oc, rr, rc) in pairs.iter().take(5) {
            eprintln!("    ours=(row={or}, col={oc})  ref=(row={rr}, col={rc})");
        }
        panic!(
            "example{index}: no single D4 transform + translation explains all \
             {} matched pairs — our master labels disagree with the authors' \
             decoder on the same image",
            pairs.len()
        );
    }
    true
}

/// Examples 1/2/3 are heavily radially-distorted author frames. The
/// distortion-aware edge sampling (Gap 18) lets their grid build, and they were
/// briefly "recovered" by the 40 % BER hard pass — but that decode is
/// *non-unique*: a distinct master origin matches the corrupted edge bits as
/// well as (or within a bit or two of) the chosen one (measured margins 0–2 out
/// of hundreds of edges). The bounded-distance uniqueness gate (Gap 19) now
/// correctly DECLINES them: a non-unique decode is a wrong absolute label
/// waiting to happen, and the detection contract forbids wrong labels far more
/// strongly than misses. These frames are therefore detection *failures*, not
/// decodes — the right behavior.
#[test]
fn author_examples_1_2_3_are_declined_as_non_unique() {
    let dir = testdata_dir();
    if !dir.exists() {
        eprintln!("[skipped] author_examples_1_2_3_are_declined_as_non_unique: {dir:?} missing");
        return;
    }
    let board = PuzzleBoardSpec::new(20, 20, 5.0).expect("board spec");
    let sweep = PuzzleBoardParams::sweep_for_board(&board);
    for index in [1usize, 2, 3] {
        let img_path = dir.join(format!("example{index}.png"));
        if !img_path.exists() {
            eprintln!("[skipped] example{index}.png missing");
            continue;
        }
        let img = ImageReader::open(&img_path)
            .expect("open")
            .decode()
            .expect("decode")
            .to_luma8();
        let result = detect::detect_puzzleboard_best(&detect::gray_view(&img), &sweep);
        assert!(
            result.is_err(),
            "example{index}: a non-unique distorted frame must be DECLINED by the \
             uniqueness gate, but it decoded — possible false positive"
        );
    }
}

/// Cross-decoder interoperability against the authors' own reference frames.
///
/// This is the only end-to-end evidence that our imported maps *and* our
/// coordinate convention agree with the reference implementation. It self-skips
/// when the local-only reference directory is absent, so it is a no-op in CI.
///
/// Frames that our detector declines are reported, never failed — recall on a
/// 640 × 480 photograph of a 501² board is not the contract under test. What is
/// under test is that every frame we *do* decode carries labels the authors'
/// decoder agrees with.
#[test]
fn interop_authors_reference_images() {
    let dir = testdata_dir();
    if !dir.exists() {
        println!("testdata/puzzleboard_reference/ not found — skipping interop tests.");
        return;
    }

    let consistent = (0..10).filter(|&i| run_one_image(i, &dir)).count();

    println!("\nSummary: {consistent}/10 reference frames decoded and cross-decoder consistent");
    assert!(
        consistent >= 1,
        "no reference frame decoded — with the reference set present, at least \
         one full-resolution author photograph must decode and agree with the \
         authors' decoder, or we have no evidence our map interoperates"
    );
}

/// Diagnostic: run detector on example0 and compare BER at our found origin
/// vs the reference oracle origin. Also dumps the first observed edges.
/// Not a failing test — run with --nocapture to see output.
///
/// Uses the opt-in `detect_with_diagnostics` channel, so it builds only with
/// the `diagnostics` feature enabled.
#[cfg(feature = "diagnostics")]
#[test]
fn diag_example0_edge_bits() {
    let dir = testdata_dir();
    let img_path = dir.join("example0.png");
    if !img_path.exists() {
        println!("example0.png not found, skipping diag");
        return;
    }

    let img = ImageReader::open(&img_path)
        .expect("open")
        .decode()
        .expect("decode")
        .to_luma8();

    let board = PuzzleBoardSpec::new(20, 20, 5.0).expect("spec");
    let sweep = PuzzleBoardParams::sweep_for_board(&board);

    // The raw per-edge observations this diagnostic needs live on the
    // detector's opt-in diagnostics channel, not the result struct — so
    // run the detector directly rather than through `detect_puzzleboard_best`.
    // Take the first sweep config that decodes.
    let view = gray_view(&img);
    let corners = detect_corners(&view, &default_chess_config()).unwrap();
    let decoded = sweep.into_iter().find_map(|params| {
        let detector = PuzzleBoardDetector::new(params).ok()?;
        let (result, diag) = detector.diagnose_with_corners(&view, &corners);
        result.ok().map(|r| (r, diag))
    });
    let (r, diag) = match decoded {
        Some(pair) => pair,
        None => {
            println!("detect failed for every sweep config");
            return;
        }
    };

    println!(
        "Found origin: row={} col={}",
        r.decode.master_origin_row, r.decode.master_origin_col
    );
    println!(
        "Decode BER={:.3}, edges={}/{}",
        r.decode.bit_error_rate, r.decode.edges_matched, r.decode.edges_observed
    );
    let alignment_matrix = r.alignment.matrix();
    println!(
        "Alignment transform: a={} b={} c={} d={}",
        alignment_matrix[0][0],
        alignment_matrix[0][1],
        alignment_matrix[1][0],
        alignment_matrix[1][1]
    );

    let edges = &diag.observed_edges;

    // Compute BER at the reference oracle origin (94, 470) = identity transform
    let (true_row, true_col) = (94i32, 470i32);
    let mut matched_true = 0usize;
    let mut matched_found = 0usize;
    let n = edges.len();

    for e in edges.iter() {
        // At true origin (identity transform assumed)
        let exp_true = match e.orientation {
            EdgeOrientation::Horizontal => horizontal_edge_bit(true_row + e.row, true_col + e.col),
            EdgeOrientation::Vertical => vertical_edge_bit(true_row + e.row, true_col + e.col),
            _ => 0,
        };
        if exp_true == e.bit {
            matched_true += 1;
        }

        // At found origin (identity transform)
        let exp_found = match e.orientation {
            EdgeOrientation::Horizontal => horizontal_edge_bit(
                r.decode.master_origin_row + e.row,
                r.decode.master_origin_col + e.col,
            ),
            EdgeOrientation::Vertical => vertical_edge_bit(
                r.decode.master_origin_row + e.row,
                r.decode.master_origin_col + e.col,
            ),
            _ => 0,
        };
        if exp_found == e.bit {
            matched_found += 1;
        }
    }

    println!(
        "At true origin ({true_row},{true_col}) identity: {matched_true}/{n} matched, BER={:.3}",
        (n - matched_true) as f32 / n as f32
    );
    println!(
        "At found origin identity: {matched_found}/{n} matched, BER={:.3}",
        (n - matched_found) as f32 / n as f32
    );

    // Try swapped: use vertical_edge_bit for H obs and vice versa
    let mut matched_swapped = 0usize;
    for e in edges.iter() {
        let exp = match e.orientation {
            EdgeOrientation::Horizontal => vertical_edge_bit(true_row + e.row, true_col + e.col),
            EdgeOrientation::Vertical => horizontal_edge_bit(true_row + e.row, true_col + e.col),
            _ => 0,
        };
        if exp == e.bit {
            matched_swapped += 1;
        }
    }
    println!(
        "At true origin with SWAPPED H/V maps: {matched_swapped}/{n} matched, BER={:.3}",
        (n - matched_swapped) as f32 / n as f32
    );

    // Try with found origin's transform applied, checking all 8 D4 transforms at true origin
    println!("\nBER at true origin for all 8 D4 transforms:");
    for (ti, &t) in GRID_TRANSFORMS_D4.iter().enumerate() {
        let matrix = t.matrix();
        let mut m = 0usize;
        for e in edges.iter() {
            let tr = matrix[0][0] * e.row + matrix[0][1] * e.col;
            let tc = matrix[1][0] * e.row + matrix[1][1] * e.col;
            let eff_h = if matrix[0][1].abs() > matrix[1][1].abs() {
                EdgeOrientation::Vertical
            } else {
                EdgeOrientation::Horizontal
            };
            let eff_v = if matrix[1][0].abs() > matrix[0][0].abs() {
                EdgeOrientation::Horizontal
            } else {
                EdgeOrientation::Vertical
            };
            let exp = match e.orientation {
                EdgeOrientation::Horizontal => match eff_h {
                    EdgeOrientation::Horizontal => {
                        horizontal_edge_bit(true_row + tr, true_col + tc)
                    }
                    _ => vertical_edge_bit(true_row + tr, true_col + tc),
                },
                EdgeOrientation::Vertical => match eff_v {
                    EdgeOrientation::Vertical => vertical_edge_bit(true_row + tr, true_col + tc),
                    _ => horizontal_edge_bit(true_row + tr, true_col + tc),
                },
                _ => 0,
            };
            if exp == e.bit {
                m += 1;
            }
        }
        println!(
            "  D4[{ti}] a={} b={} c={} d={}: {m}/{n} matched, BER={:.3}",
            matrix[0][0],
            matrix[0][1],
            matrix[1][0],
            matrix[1][1],
            (n - m) as f32 / n as f32
        );
    }

    // Now try with the correct linear transform applied (without translation).
    let matrix = r.alignment.matrix();
    let mut matched_true_t = 0usize;
    for e in edges.iter() {
        // Apply the found transform to the edge coords
        let tr = matrix[0][0] * e.row + matrix[0][1] * e.col;
        let tc = matrix[1][0] * e.row + matrix[1][1] * e.col;
        // Compute effective orientation after transform
        let eff_orient_h = if matrix[0][1].abs() > matrix[1][1].abs() {
            EdgeOrientation::Vertical
        } else {
            EdgeOrientation::Horizontal
        };
        let eff_orient_v = if matrix[1][0].abs() > matrix[0][0].abs() {
            EdgeOrientation::Horizontal
        } else {
            EdgeOrientation::Vertical
        };
        // Check against true origin with this transform
        let exp = match e.orientation {
            EdgeOrientation::Horizontal => match eff_orient_h {
                EdgeOrientation::Horizontal => horizontal_edge_bit(true_row + tr, true_col + tc),
                EdgeOrientation::Vertical => vertical_edge_bit(true_row + tr, true_col + tc),
                _ => 0,
            },
            EdgeOrientation::Vertical => match eff_orient_v {
                EdgeOrientation::Horizontal => horizontal_edge_bit(true_row + tr, true_col + tc),
                EdgeOrientation::Vertical => vertical_edge_bit(true_row + tr, true_col + tc),
                _ => 0,
            },
            _ => 0,
        };
        if exp == e.bit {
            matched_true_t += 1;
        }
    }
    println!(
        "At true origin with found transform: {matched_true_t}/{n} matched, BER={:.3}",
        (n - matched_true_t) as f32 / n as f32
    );

    // Print all detected corners with their local grid coords and pixel positions
    println!("\nDetected corners (local i,j → master col,row → pixel x,y):");
    let sorted_corners: Vec<_> = r.corners.iter().collect();
    // Need local grid coords from the observed edges...
    // Print master coords and pixel positions:
    for c in sorted_corners.iter().take(20) {
        let g = c.grid;
        println!(
            "  master=({},{}) px=({:.1},{:.1})",
            g.v, g.u, c.position.x, c.position.y
        );
    }

    // Stats on edge coordinate ranges
    let (rmin, rmax, cmin, cmax) = edges.iter().fold(
        (i32::MAX, i32::MIN, i32::MAX, i32::MIN),
        |(rmin, rmax, cmin, cmax), e| {
            (
                rmin.min(e.row),
                rmax.max(e.row),
                cmin.min(e.col),
                cmax.max(e.col),
            )
        },
    );
    println!("\nEdge coord ranges: r=[{rmin},{rmax}], c=[{cmin},{cmax}]");

    // Dump first 20 edges
    println!("\nFirst 20 observed edges (row, col, orient, bit, conf):");
    for e in edges.iter().take(20) {
        let orient = match e.orientation {
            EdgeOrientation::Horizontal => "H",
            EdgeOrientation::Vertical => "V",
            _ => "?",
        };
        let exp_true = match e.orientation {
            EdgeOrientation::Horizontal => horizontal_edge_bit(true_row + e.row, true_col + e.col),
            EdgeOrientation::Vertical => vertical_edge_bit(true_row + e.row, true_col + e.col),
            _ => 0,
        };
        println!(
            "  {orient} r={:3} c={:3} bit={} conf={:.2} exp_true={} match={}",
            e.row,
            e.col,
            e.bit,
            e.confidence,
            exp_true,
            if e.bit == exp_true { "Y" } else { "N" }
        );
    }
}
