import json
import math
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


def test_on_refiner_reject_round_trips_and_absent_is_drop() -> None:
    ChessStrategyConfig = calib_targets.ChessStrategyConfig
    OnRefinerReject = calib_targets.OnRefinerReject
    cfg = ChessStrategyConfig(on_refiner_reject=OnRefinerReject.DROP)
    assert "on_refiner_reject" not in cfg.to_dict()
    assert ChessStrategyConfig.from_dict(cfg.to_dict()).on_refiner_reject == OnRefinerReject.DROP
    keep = ChessStrategyConfig()
    assert keep.on_refiner_reject == OnRefinerReject.KEEP_CENTER_OF_MASS
    assert ChessStrategyConfig.from_dict(keep.to_dict()) == keep
    with pytest.raises(ValueError, match="on_refiner_reject"):
        ChessStrategyConfig.from_dict({"on_refiner_reject": "maybe"})


def test_chess_config_default_matches_rust_shape() -> None:
    # The default ``ChessConfig()`` must produce the exact wire shape
    # that ``calib_targets::detect::default_chess_config()`` emits via
    # ``serde_json``. Keep this hardcoded — if the Rust side renames a
    # field or swaps a tagged variant, this test fails loudly.
    cfg = calib_targets.ChessConfig()
    expected = {
        "strategy": {
            "chess": {
                "ring": "canonical",
                "center_of_mass": {"radius": 2},
                "on_refiner_reject": "keep_center_of_mass",
            }
        },
        "threshold": 15.0,
        "detection": {"nms_radius": 2, "min_cluster_size": 2},
        "multiscale": "single_scale",
        "upscale": "disabled",
        "orientation_method": "ring_fit",
        "merge_radius": 3.0,
        "refiner": {
            "saddle_point": {
                "radius": 2,
                "det_margin": 1e-3,
                "max_offset": 1.5,
                "min_abs_det": 1e-4,
            }
        },
        "uncertainty": "off",
    }
    assert cfg.to_dict() == expected
    assert calib_targets.ChessConfig.from_dict(expected).to_dict() == expected


def test_chess_config_without_refiner_round_trips() -> None:
    cfg = calib_targets.ChessConfig(refiner=None)
    data = cfg.to_dict()
    assert data["refiner"] is None
    assert calib_targets.ChessConfig.from_dict(data) == cfg
    # An absent key means no refiner, as in Rust.
    del data["refiner"]
    assert calib_targets.ChessConfig.from_dict(data) == cfg


def test_chess_config_uncertainty_knobs_round_trip() -> None:
    Uncertainty = calib_targets.Uncertainty
    for uncertainty, wire in (
        (Uncertainty.off(), "off"),
        (Uncertainty.propagated(), {"propagated": {"noise": "estimate"}}),
        (
            Uncertainty.propagated(noise_sigma=2.5),
            {"propagated": {"noise": {"known": 2.5}}},
        ),
    ):
        cfg = calib_targets.ChessConfig(uncertainty=uncertainty)
        data = cfg.to_dict()
        assert data["uncertainty"] == wire
        assert calib_targets.ChessConfig.from_dict(data) == cfg
    # Optional on the wire (Rust `#[serde(default)]`); the default is off.
    partial = calib_targets.ChessConfig.from_dict({"threshold": 15.0})
    assert partial.uncertainty == Uncertainty.off()


def test_uncertainty_is_validated_and_immutable() -> None:
    Uncertainty = calib_targets.Uncertainty
    for bad in (-1.0, math.nan, math.inf):
        with pytest.raises(ValueError):
            Uncertainty.propagated(noise_sigma=bad)
    with pytest.raises(AttributeError):
        Uncertainty.off().kind = "propagated"  # type: ignore[misc]


def test_chess_config_rejects_moved_and_unknown_keys() -> None:
    """chess-corners 2.0 config loaders reject unknown keys; so does Python."""
    base = calib_targets.ChessConfig().to_dict()
    with pytest.raises(ValueError, match="moved in chess-corners 2.0"):
        calib_targets.ChessConfig.from_dict({**base, "noise_sigma": 2.0})
    with pytest.raises(ValueError, match="moved in chess-corners 2.0"):
        calib_targets.ChessStrategyConfig.from_dict(
            {"ring": "canonical", "refiner": {"center_of_mass": {"radius": 2}}}
        )
    with pytest.raises(ValueError, match="has no keys"):
        calib_targets.ChessConfig.from_dict({**base, "treshold": 15.0})
    with pytest.raises(ValueError, match="1.x uncertainty string"):
        calib_targets.ChessConfig.from_dict({**base, "uncertainty": "propagated"})


def test_chess_config_threshold_is_a_bare_number() -> None:
    cfg = calib_targets.ChessConfig(threshold=8.0)
    assert cfg.to_dict()["threshold"] == 8.0
    restored = calib_targets.ChessConfig.from_dict(cfg.to_dict())
    assert restored.to_dict() == cfg.to_dict()


def test_pre_1_0_tagged_threshold_is_rejected() -> None:
    """The old ``{"absolute": v}`` / ``{"relative": f}`` shape must not pass.

    ChESS has no relative mode since chess-corners 1.0, so silently coercing
    such a config would change how many corners it accepts without telling
    the caller.
    """
    base = calib_targets.ChessConfig().to_dict()
    for legacy in ({"absolute": 8.0}, {"relative": 0.15}):
        with pytest.raises(ValueError, match="pre-1.0 tagged-enum shape"):
            calib_targets.ChessConfig.from_dict({**base, "threshold": legacy})


def test_detection_knobs_moved_off_the_strategy_payload() -> None:
    """``nms_radius`` / ``min_cluster_size`` under ``strategy.chess`` must fail."""
    with pytest.raises(ValueError, match="moved in chess-corners"):
        calib_targets.ChessStrategyConfig.from_dict(
            {"ring": "canonical", "nms_radius": 3}
        )


def test_chess_config_tagged_subtrees() -> None:
    cfg = calib_targets.ChessConfig(
        threshold=10.0,
        multiscale=calib_targets.MultiscaleConfig.pyramid(levels=2, min_size=64),
        upscale=calib_targets.UpscaleConfig.fixed(2),
        orientation_method=calib_targets.OrientationMethod.DISK_FIT,
    )
    serialized = cfg.to_dict()
    assert serialized["multiscale"] == {
        "pyramid": {"levels": 2, "min_size": 64, "refinement_radius": 3}
    }
    assert serialized["upscale"] == {"fixed": 2}
    assert serialized["orientation_method"] == "disk_fit"
    restored = calib_targets.ChessConfig.from_dict(serialized)
    assert restored.to_dict() == serialized


def test_chess_config_refiner_round_trip() -> None:
    cfg = calib_targets.ChessConfig(
        strategy=calib_targets.DetectionStrategy.chess(
            calib_targets.ChessStrategyConfig(
                center_of_mass=calib_targets.CenterOfMassConfig(radius=3)
            )
        ),
        refiner=calib_targets.ImageRefiner.saddle_point(
            calib_targets.SaddlePointConfig(radius=3)
        ),
    )
    serialized = cfg.to_dict()
    assert serialized["strategy"]["chess"]["center_of_mass"] == {"radius": 3}
    assert serialized["refiner"] == {
        "saddle_point": {
            "radius": 3,
            "det_margin": 1e-3,
            "max_offset": 1.5,
            "min_abs_det": 1e-4,
        }
    }
    restored = calib_targets.ChessConfig.from_dict(serialized)
    assert restored == cfg


def test_chess_config_rejects_old_flat_shape() -> None:
    bad = {"threshold_mode": "absolute", "threshold_value": 15.0}
    with pytest.raises(ValueError, match="pre-0.10 flat shape"):
        calib_targets.ChessConfig.from_dict(bad)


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
        "noise_sigma": 1.25,
        "covariance_coverage": 1.0,
        "median_sigma_px": 0.125,
        "p95_sigma_px": 0.25,
        "local_residual_count": 12,
        "local_residual_rms_px": 0.5,
        "variance_factor_count": 10,
        "variance_factor": None,
    }


def _sample_chessboard_result() -> dict:
    # Schema matches `serde_json::to_value(
    # calib_targets_chessboard::ChessboardDetection)` byte-for-byte.
    # `cell_size` is serialized unconditionally on the Rust side.
    return {
        "corners": [
            {
                "position": [10.0, 20.0],
                "position_covariance": {"xx": 0.25, "xy": -0.125, "yy": 0.5},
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
                "position_covariance": {"xx": 0.0625, "xy": 0.0, "yy": 0.0625},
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
                "position_covariance": None,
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
                "position_covariance": {"xx": 0.5, "xy": 0.25, "yy": 1.0},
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


def test_grid_transform_rejects_unknown_lattice() -> None:
    with pytest.raises(ValueError, match="square.*hex"):
        calib_targets.GridTransform.from_dict(
            {
                "lattice": "triangular",
                "matrix": [[1, 0], [0, 1]],
                "translation": [0, 0],
            }
        )
