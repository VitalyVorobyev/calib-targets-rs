from __future__ import annotations

from enum import Enum

from ._generated_dictionary import DICTIONARY_NAMES, DictionaryName


class TargetKind(str, Enum):
    CHESSBOARD = "chessboard"
    CHARUCO = "charuco"
    CHECKERBOARD_MARKER = "checkerboard_marker"
    PUZZLE_BOARD = "puzzle_board"
    # Spelled to match the printable spec's tag, which chose `puzzlepole` over
    # the `puzzle_board` / `puzzleboard` split its sibling carries. One
    # spelling per target across the workspace.
    PUZZLE_POLE = "puzzlepole"


class CirclePolarity(str, Enum):
    WHITE = "white"
    BLACK = "black"


class MarkerLayout(str, Enum):
    OPENCV_CHARUCO = "opencv_charuco"


class SearchScale(str, Enum):
    """Resolution at which corners are searched, relative to the image. A higher
    one finds smaller squares and costs time in proportion to its pixels.
    Positions are always pixels of the input image."""

    HALF = "half"
    FULL = "full"
    DOUBLE = "double"
    TRIPLE = "triple"
    QUADRUPLE = "quadruple"


class OnReject(str, Enum):
    """What happens to a corner the image refiner rejects: drop it, or keep it at
    the center of mass of the detector's response."""

    DROP = "drop"
    KEEP_CENTER_OF_MASS = "keep_center_of_mass"


class OrientationMethod(str, Enum):
    """How the directions of the two grid axes are fitted at each corner.
    ``DISK_FIT`` is more accurate and several times slower."""

    RING_FIT = "ring_fit"
    DISK_FIT = "disk_fit"


__all__ = [
    "DICTIONARY_NAMES",
    "DictionaryName",
    "TargetKind",
    "CirclePolarity",
    "MarkerLayout",
    "SearchScale",
    "OnReject",
    "OrientationMethod",
]
