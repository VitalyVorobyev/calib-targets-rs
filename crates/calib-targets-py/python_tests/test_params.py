import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

import calib_targets


def _image() -> np.ndarray:
    return np.zeros((32, 32), dtype=np.uint8)


def test_detect_chessboard_typed_params() -> None:
    # `ChessboardParams` has no `min_corners` field; `min_labeled_corners`
    # is the output floor and `min_corner_strength` is the Stage-1 pre-filter.
    params = calib_targets.ChessboardParams(min_corner_strength=0.1)
    result = calib_targets.detect_chessboard(_image(), params=params)
    assert result is None or isinstance(result, calib_targets.ChessboardDetectionResult)


def test_detect_charuco_typed_params() -> None:
    board = calib_targets.CharucoBoardSpec(
        rows=3,
        cols=3,
        cell_size=1.0,
        marker_size_rel=0.75,
        dictionary="DICT_4X4_50",
        marker_layout=calib_targets.MarkerLayout.OPENCV_CHARUCO,
    )
    params = calib_targets.CharucoDetectorParams(board=board)
    try:
        result = calib_targets.detect_charuco(_image(), params=params)
    except RuntimeError:
        result = None
    assert result is None or isinstance(result, calib_targets.CharucoDetection)


def test_detect_marker_board_typed_layout() -> None:
    layout = calib_targets.MarkerBoardLayout(
        rows=6,
        cols=8,
        circles=(
            calib_targets.MarkerCircleSpec(i=2, j=2, polarity=calib_targets.CirclePolarity.WHITE),
            calib_targets.MarkerCircleSpec(i=3, j=2, polarity=calib_targets.CirclePolarity.BLACK),
            calib_targets.MarkerCircleSpec(i=2, j=3, polarity=calib_targets.CirclePolarity.WHITE),
        ),
    )
    params = calib_targets.MarkerBoardParams(board=layout)
    result = calib_targets.detect_marker_board(_image(), params=params)
    assert result is None or isinstance(result, calib_targets.MarkerBoardDetection)


def test_detect_puzzleboard_typed_params() -> None:
    board = calib_targets.PuzzleBoardSpec(rows=10, cols=10, cell_size=1.0)
    params = calib_targets.PuzzleBoardParams.for_board(board)
    try:
        result = calib_targets.detect_puzzleboard(_image(), params=params)
    except RuntimeError:
        result = None
    assert result is None or isinstance(result, calib_targets.PuzzleBoardDetection)


def test_dict_inputs_are_rejected() -> None:
    with pytest.raises(TypeError):
        calib_targets.detect_chessboard(_image(), params={"min_corners": 16})  # type: ignore[arg-type]

    board = calib_targets.CharucoBoardSpec(
        rows=3,
        cols=3,
        cell_size=1.0,
        marker_size_rel=0.75,
        dictionary="DICT_4X4_50",
        marker_layout=calib_targets.MarkerLayout.OPENCV_CHARUCO,
    )
    params = calib_targets.CharucoDetectorParams(board=board)
    with pytest.raises(TypeError):
        calib_targets.detect_charuco(_image(), chess_cfg={"threshold": {"absolute": 15.0}}, params=params)  # type: ignore[arg-type]

    puzzle_params = calib_targets.PuzzleBoardParams.for_board(
        calib_targets.PuzzleBoardSpec(rows=10, cols=10, cell_size=1.0)
    )
    with pytest.raises(TypeError):
        calib_targets.detect_puzzleboard(_image(), params=puzzle_params, chess_cfg={"threshold": {"absolute": 15.0}})  # type: ignore[arg-type]


def test_chessboard_params_roundtrip() -> None:
    # Exercise stable-core and advanced fields (scalar + both struct knobs) to
    # confirm the round-trip covers the nested DetectorParams shape.
    params = calib_targets.ChessboardParams(
        min_corner_strength=0.25,
        cluster_tol_deg=10.0,
        max_booster_iters=5,
        topological=calib_targets.TopologicalParams(axis_align_tol_rad=0.30),
        component_merge=calib_targets.LocalMergeParams(min_overlap=3),
    )
    serialized = params.to_dict()
    restored = calib_targets.ChessboardParams.from_dict(serialized)
    assert restored.to_dict() == serialized
    assert serialized["advanced"]["component_merge"]["min_overlap"] == 3


def test_chessboard_params_no_graph_build_algorithm() -> None:
    # `graph_build_algorithm` was removed (topological is the only builder, and
    # the field would be rejected by Rust's `deny_unknown_fields`). It must not
    # exist as a field, a constructor kwarg, or a serialized key.
    default = calib_targets.ChessboardParams()
    assert not hasattr(default, "graph_build_algorithm")
    with pytest.raises(TypeError):
        calib_targets.ChessboardParams(graph_build_algorithm="topological")  # type: ignore[call-arg]

    payload = default.to_dict()
    assert "graph_build_algorithm" not in payload
    # The wire payload carries only the three stable keys plus the nested
    # advanced block — no `chess` carrier, no removed selector.
    assert set(payload) == {
        "min_corner_strength",
        "min_labeled_corners",
        "max_components",
        "advanced",
    }

    # Overrides are forwarded through the plain constructor.
    preset = calib_targets.ChessboardParams(min_labeled_corners=16)
    assert preset.min_labeled_corners == 16


def test_chessboard_advanced_block_is_complete() -> None:
    # The nested `advanced` block must carry every Rust `ChessboardAdvancedTuning` field
    # (the Rust struct has no serde defaults; an omitted field fails to
    # deserialize). Pin the exact key set here so any Rust field add/rename is
    # caught at the binding boundary.
    advanced = calib_targets.ChessboardParams().to_dict()["advanced"]
    assert set(advanced) == {
        "topological",
        "component_merge",
        "num_bins",
        "max_iters_2means",
        "cluster_tol_deg",
        "cluster_sigma_k",
        "peak_min_separation_deg",
        "min_peak_weight_fraction",
        "attach_search_rel",
        "attach_axis_tol_deg",
        "attach_ambiguity_factor",
        "step_tol",
        "edge_axis_tol_deg",
        "enable_weak_cluster_rescue",
        "weak_cluster_tol_deg",
        "max_booster_iters",
        "enable_geometry_only_recovery",
        "geometry_recovery_tol_rel",
        "geometry_check_line_tol_rel",
        "geometry_check_local_h_tol_rel",
        "line_min_members",
        "validate_step_aware",
        "enable_final_edge_shape_check",
    }
    assert set(advanced["component_merge"]) == {
        "position_tol_rel",
        "cell_size_ratio_tol",
        "min_overlap",
        "max_components",
    }


def test_topological_trace_wrapper_shape() -> None:
    params = calib_targets.ChessboardParams()
    payload = calib_targets.trace_chessboard_topological(_image(), params=params)
    assert payload["schema"] == 1
    assert payload["image"] == {"width": 32, "height": 32}
    assert isinstance(payload["corners"], list)
    assert "trace" in payload
    assert "detections" in payload


def test_topo_grid_regression_evaluator_smoke(tmp_path: Path) -> None:
    repo = Path(__file__).resolve().parents[3]
    image = repo / "testdata/02-topo-grid/GeminiChess3.png"
    if not image.exists():
        pytest.skip("topological regression fixture is not available")

    script = repo / "scripts/evaluate_topo_grid_regression.py"
    subprocess.run(
        [
            sys.executable,
            str(script),
            "--image",
            image.name,
            "--algorithm",
            "topological",
            "--repeats",
            "1",
            "--warmup",
            "0",
            "--output-dir",
            str(tmp_path),
        ],
        cwd=repo,
        check=True,
        capture_output=True,
        text=True,
    )
    report_path = tmp_path / "report.json"
    payload = json.loads(report_path.read_text())
    assert payload["runs"]
    assert payload["runs"][0]["labelled_count"] >= 42


def test_puzzleboard_params_roundtrip() -> None:
    params = calib_targets.PuzzleBoardParams.for_board(
        calib_targets.PuzzleBoardSpec(rows=12, cols=13, cell_size=2.5, origin_row=4, origin_col=7)
    )
    params.decode.search_mode = calib_targets.PuzzleBoardSearchMode.fixed_board()
    params.decode.scoring_mode = calib_targets.PuzzleBoardScoringMode.soft_log_likelihood()
    params.decode.symmetry_mode = calib_targets.PuzzleBoardSymmetryMode.rotations_and_reflections()
    params.decode.max_bit_error_rate = 0.25
    params.decode.bit_likelihood_slope = 15.0
    params.decode.per_bit_floor = -5.0
    params.decode.alignment_min_margin = 0.05
    serialized = params.to_dict()
    restored = calib_targets.PuzzleBoardParams.from_dict(serialized)
    assert restored.to_dict() == serialized


def test_puzzleboard_printing_roundtrip() -> None:
    doc = calib_targets.PrintableTargetDocument(
        target=calib_targets.PuzzleBoardTargetSpec(
            rows=10,
            cols=10,
            square_size_mm=12.0,
            origin_row=1,
            origin_col=2,
        )
    )
    restored = calib_targets.PrintableTargetDocument.from_dict(doc.to_dict())
    assert restored.to_dict() == doc.to_dict()


def _sample_quality() -> dict:
    # The Rust `DetectionQuality` serde shape: every key, `null` when unset.
    return {
        "local_residual_count": 12,
        "local_residual_rms_px": 0.5,
    }


def _sample_chessboard_result() -> dict:
    # Schema matches `serde_json::to_value(
    # calib_targets_chessboard::ChessboardDetection)` byte-for-byte.
    # `cell_size` is serialized unconditionally on the Rust side.
    return {
        "corners": [
            {
                "position": [10.0, 20.0],
                "grid": {"u": 0, "v": 1},
                "input_index": 0,
                "score": 0.9,
            }
        ],
        "cell_size": 41.5,
        "quality": _sample_quality(),
    }


def _sample_charuco_result() -> dict:
    return {
        "corners": [
            {
                "position": [10.0, 20.0],
                "grid": {"u": 0, "v": 1},
                "id": 4,
                "target_position": [1.0, 2.0],
                "score": 0.95,
            }
        ],
        "markers": [
            {
                "id": 1,
                "gc": {"u": 2, "v": 3},
                "rotation": 0,
                "hamming": 0,
                "score": 1.0,
                "border_score": 0.99,
                "code": 1234,
                "inverted": False,
                "corners_rect": [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                "corners_img": [[2.0, 2.0], [3.0, 2.0], [3.0, 3.0], [2.0, 3.0]],
            }
        ],
        "alignment": {
            "lattice": "square",
            "matrix": [[1, 0], [0, 1]],
            "translation": [0, 0],
        },
        "quality": _sample_quality(),
    }


def _sample_marker_board_result() -> dict:
    return {
        "corners": [
            {
                "position": [10.0, 20.0],
                "grid": {"u": 0, "v": 1},
                "id": None,
                "target_position": None,
                "score": 0.9,
            }
        ],
        "alignment": {
            "lattice": "square",
            "matrix": [[1, 0], [0, 1]],
            "translation": [1, 2],
        },
        "quality": _sample_quality(),
    }


def _sample_puzzleboard_result() -> dict:
    return {
        "corners": [
            {
                "position": [10.0, 20.0],
                "grid": {"u": 4, "v": 5},
                "id": 2509,
                "target_position": [4.0, 5.0],
                "score": 0.9,
            }
        ],
        "alignment": {
            "lattice": "square",
            "matrix": [[1, 0], [0, 1]],
            "translation": [4, 5],
        },
        "decode": {
            "edges_observed": 24,
            "edges_matched": 24,
            "mean_confidence": 0.95,
            "bit_error_rate": 0.0,
            "logical_bits": 18,
            "logical_bit_error_rate": 0.0,
            "dot_dissent_rate": 0.0,
            "master_origin_row": 5,
            "master_origin_col": 4,
        },
        "quality": _sample_quality(),
    }


def test_result_roundtrip() -> None:
    chess_raw = _sample_chessboard_result()
    assert calib_targets.ChessboardDetectionResult.from_dict(chess_raw).to_dict() == chess_raw

    charuco_raw = _sample_charuco_result()
    assert calib_targets.CharucoDetection.from_dict(charuco_raw).to_dict() == charuco_raw

    marker_raw = _sample_marker_board_result()
    assert (
        calib_targets.MarkerBoardDetection.from_dict(marker_raw).to_dict()
        == marker_raw
    )

    puzzle_raw = _sample_puzzleboard_result()
    assert (
        calib_targets.PuzzleBoardDetection.from_dict(puzzle_raw).to_dict()
        == puzzle_raw
    )


def test_result_from_dict_rejects_unknown_keys() -> None:
    bad = _sample_chessboard_result()
    bad["unknown"] = 123
    with pytest.raises(ValueError):
        calib_targets.ChessboardDetectionResult.from_dict(bad)


#: What ``to_dict()`` of 0.19.2 gave for one image of each target, cut to two
#: corners and one marker. ``with_covariance`` is a chessboard found with
#: ``Uncertainty.propagated``, the others with the default config.
SAVED_BY_0_19 = json.loads(
    (Path(__file__).parent / "results_0_19_2.json").read_text(encoding="utf-8")
)


@pytest.mark.parametrize("name", sorted(SAVED_BY_0_19.keys() - {"with_covariance"}))
def test_a_result_saved_by_0_19_can_be_read(name: str) -> None:
    saved = SAVED_BY_0_19[name]
    result = getattr(calib_targets, name).from_dict(saved).to_dict()

    for old, new in zip(saved["corners"], result["corners"], strict=True):
        assert old.pop("position_covariance") is None
        assert new == old
    quality = result.pop("quality", {})
    assert quality.items() <= saved.pop("quality").items()
    assert {**result, "corners": None} == {**saved, "corners": None}


def test_a_removed_key_that_holds_a_value_is_named() -> None:
    saved = SAVED_BY_0_19["with_covariance"]
    read = calib_targets.ChessboardDetectionResult.from_dict
    with pytest.raises(ValueError, match="'position_covariance'.*migration.html"):
        read(saved)
    for corner in saved["corners"]:
        del corner["position_covariance"]
    with pytest.raises(ValueError, match="'noise_sigma'.*'variance_factor'"):
        read(saved)


def test_grid_transform_rejects_unknown_lattice() -> None:
    with pytest.raises(ValueError, match="square.*hex"):
        calib_targets.GridTransform.from_dict(
            {
                "lattice": "triangular",
                "matrix": [[1, 0], [0, 1]],
                "translation": [0, 0],
            }
        )
