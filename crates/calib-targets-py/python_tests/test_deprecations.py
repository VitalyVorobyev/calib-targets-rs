"""The corner settings that chess-corners 3.0 removes.

Setting one raises a ``DeprecationWarning`` at the caller's line. The defaults,
their round trips and the sweep presets raise none.
"""

from __future__ import annotations

import warnings
from collections.abc import Callable

import numpy as np
import pytest

import calib_targets as ct


def _default_configs() -> None:
    config = ct.ChessConfig()
    assert ct.ChessConfig.from_dict(config.to_dict()) == config
    ct.ChessConfig.from_dict({})
    ct.ChessConfig(
        threshold=40.0,
        upscale=ct.UpscaleConfig.fixed(2),
        orientation_method=ct.OrientationMethod.DISK_FIT,
        refiner=ct.ImageRefiner.saddle_point(ct.SaddlePointConfig(radius=3)),
        uncertainty=ct.Uncertainty.off(),
    )


def _the_values_that_stay() -> None:
    ct.ChessConfig(
        strategy=ct.DetectionStrategy.chess(
            ct.ChessStrategyConfig(
                ring=ct.ChessRing.CANONICAL,
                center_of_mass=ct.CenterOfMassConfig(radius=2),
            )
        ),
        detection=ct.DetectionParams(nms_radius=2, min_cluster_size=2),
        multiscale=ct.MultiscaleConfig.pyramid(
            levels=2, min_size=128, refinement_radius=3
        ),
        merge_radius=3,
    )


def _sweep_presets() -> None:
    charuco = ct.CharucoBoardSpec(
        rows=5, cols=7, cell_size=20.0, marker_size_rel=0.75, dictionary="DICT_4X4_50"
    )
    for charuco_params in ct.CharucoParams.sweep_for_board(charuco):
        ct.CharucoParams.from_dict(charuco_params.to_dict())
    puzzle = ct.PuzzleBoardSpec(rows=10, cols=10, cell_size=12.0)
    for puzzle_params in ct.PuzzleBoardParams.sweep_for_board(puzzle):
        ct.PuzzleBoardParams.from_dict(puzzle_params.to_dict())


def _detection() -> None:
    image = np.zeros((32, 32), dtype=np.uint8)
    assert ct.detect_chessboard(image, chess_cfg=ct.ChessConfig()) is None


@pytest.mark.parametrize(
    "use", [_default_configs, _the_values_that_stay, _sweep_presets, _detection]
)
def test_defaults_presets_and_the_values_that_stay_do_not_warn(
    use: Callable[[], None],
) -> None:
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        use()


def _assign() -> None:
    config = ct.ChessConfig()
    config.detection.nms_radius = 3


DEPRECATED_USES: list[tuple[str, Callable[[], object]]] = [
    (r"radius .* at 2\b", lambda: ct.CenterOfMassConfig(radius=3)),
    (r"det_margin .* at 0\.001\b", lambda: ct.SaddlePointConfig(det_margin=0.01)),
    (r"max_offset .* at 1\.5\b", lambda: ct.SaddlePointConfig(max_offset=2.0)),
    (r"min_abs_det .* at 0\.0001\b", lambda: ct.SaddlePointConfig(min_abs_det=1e-3)),
    (r"levels .* at 2\b", lambda: ct.MultiscaleConfig.pyramid()),
    (r"min_size .* at 128\b", lambda: ct.MultiscaleConfig.pyramid(2, min_size=64)),
    (
        r"refinement_radius .* at 3\b",
        lambda: ct.MultiscaleConfig.pyramid(2, refinement_radius=4),
    ),
    (r"ring .* at 'canonical'", lambda: ct.ChessStrategyConfig(ring=ct.ChessRing.BROAD)),
    (r"nms_radius .* at 2\b", lambda: ct.DetectionParams(nms_radius=3)),
    (r"min_cluster_size .* at 2\b", lambda: ct.DetectionParams(min_cluster_size=1)),
    (r"merge_radius .* at 3\.0\b", lambda: ct.ChessConfig(merge_radius=2.0)),
    (r"position covariance", lambda: ct.Uncertainty.propagated()),
    (r"nms_radius", _assign),
    (
        r"merge_radius",
        lambda: ct.ChessConfig.from_dict({"merge_radius": 2.0}),
    ),
    (
        r"position covariance",
        lambda: ct.ChessConfig.from_dict(
            {"uncertainty": {"propagated": {"noise": "estimate"}}}
        ),
    ),
]


@pytest.mark.parametrize(("message", "use"), DEPRECATED_USES)
def test_every_deprecated_use_warns_once_at_the_callers_line(
    message: str, use: Callable[[], object]
) -> None:
    with pytest.warns(DeprecationWarning, match=message) as caught:
        use()
    assert [w.filename for w in caught] == [__file__]
