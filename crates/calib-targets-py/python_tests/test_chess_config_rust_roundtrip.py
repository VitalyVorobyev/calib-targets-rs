"""The Python ``ChessConfig`` against the Rust config it stands for."""

from __future__ import annotations

from pathlib import Path

import numpy as np
import pytest
from PIL import Image

import calib_targets as ct
from calib_targets import _core


TESTDATA = Path(__file__).resolve().parents[3] / "testdata"

DEFAULT = {
    "threshold": 15.0,
    "scale": "full",
    "refiner": {"saddle_point": {"radius": 2, "on_reject": "keep_center_of_mass"}},
    "orientation": "ring_fit",
}


def _load_gray(name: str) -> np.ndarray:
    return np.asarray(Image.open(TESTDATA / name).convert("L"), dtype=np.uint8)


def test_the_default_is_the_rust_default() -> None:
    assert ct.ChessConfig().to_dict() == DEFAULT
    assert _core.complete_chess_config({}) == DEFAULT
    assert ct.ChessConfig.from_dict({}) == ct.ChessConfig()


@pytest.mark.parametrize("omitted", DEFAULT)
def test_an_omitted_key_has_its_default(omitted: str) -> None:
    config = ct.ChessConfig(
        threshold=8.0,
        scale=ct.SearchScale.DOUBLE,
        refiner=None,
        orientation=ct.OrientationMethod.DISK_FIT,
    )
    data = config.to_dict()
    assert ct.ChessConfig.from_dict(data) == config
    del data[omitted]
    expected = {**data, omitted: DEFAULT[omitted]}
    assert ct.ChessConfig.from_dict(data).to_dict() == expected


def test_a_refiner_drops_what_it_rejects_unless_told_otherwise() -> None:
    config = ct.ChessConfig(refiner=ct.SaddlePoint(3))
    assert config.to_dict()["refiner"] == {
        "saddle_point": {"radius": 3, "on_reject": "drop"}
    }
    assert ct.ChessConfig.from_dict({"refiner": {"saddle_point": {"radius": 3}}}) == config


def test_detection_reads_partial_dicts_like_full_ones() -> None:
    image = _load_gray("mid.png")
    default = _core.detect_chessboard(image)
    assert default is not None
    assert _core.detect_chessboard(image, chess_cfg=DEFAULT) == default
    assert _core.detect_chessboard(image, chess_cfg={"scale": "full"}) == default
    without_refiner = _core.detect_chessboard(image, chess_cfg={"refiner": None})
    assert without_refiner is not None
    assert without_refiner != default


@pytest.mark.parametrize(
    ("config", "message"),
    [
        ({"upscale": {"fixed": 2}}, "`upscale`.*double"),
        ({"uncertainty": "off"}, "uncertainty"),
        ({"treshold": 15.0}, "treshold"),
        ({"scale": "sextuple"}, "sextuple"),
        ({"threshold": {"absolute": 15.0}}, "expected f32"),
        ("fast", "ChessConfig"),
    ],
)
def test_a_wrong_config_raises_with_the_reason(config: object, message: str) -> None:
    with pytest.raises(ValueError, match=message):
        ct.ChessConfig.from_dict(config)  # type: ignore[arg-type]


def test_a_removed_key_is_explained_wherever_a_config_is_read() -> None:
    """The same text, not serde's list of the known fields."""
    removed = {"upscale": {"fixed": 2}}
    image = _load_gray("mid.png")
    board = ct.PuzzleBoardSpec(rows=10, cols=10, cell_size=12.0)
    params = {**ct.PuzzleBoardParams.for_board(board).to_dict(), "chess": removed}
    for read in (
        lambda: ct.ChessConfig.from_dict(removed),
        lambda: ct.PuzzleBoardParams.from_dict(params),
        lambda: _core.detect_chessboard(image, chess_cfg=removed),
        lambda: _core.detect_puzzleboard(image, params=params),
    ):
        with pytest.raises(ValueError, match="`upscale`.*double") as error:
            read()
        assert "unknown field" not in str(error.value)
