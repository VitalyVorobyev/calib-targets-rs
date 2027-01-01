"""Typed configuration dataclasses for calib-targets detection.

All config types use concrete defaults matching the Rust side, so users can
construct a config with zero arguments and get reasonable behavior.

The multi-config sweep presets (``ChessboardParams.sweep_default`` and the
``*.sweep_for_board`` classmethods) are **not** re-implemented here: each one
delegates to the corresponding Rust preset through :mod:`calib_targets._core`
and parses the returned config dicts back with ``from_dict``. Hand-porting a
preset is what let the Python and Rust sweeps drift onto different axes;
computing them in one place makes that impossible.
"""

from __future__ import annotations

import math
import sys
import warnings
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any

from . import _core
from .enums import CirclePolarity, DictionaryName, MarkerLayout


# ---------------------------------------------------------------------------
# ChESS corner detector config (tagged-enum, matching Rust DetectorConfig)
#
# The Rust side is ``chess_corners::DetectorConfig``, a tagged-enum tree:
# strategy / threshold / detection / multiscale / upscale /
# orientation_method / merge_radius / refiner / uncertainty. The Python
# user-facing class is ``ChessConfig`` so the
# import name from ``calib_targets`` stays stable across the 0.8 → 0.10
# migration; semantically it carries the full ``DetectorConfig``.
# ---------------------------------------------------------------------------


# Settings that chess-corners 3.0 replaces by a constant, and that constant.
_FUTURE_CONSTANTS: dict[tuple[str, str], int | float | str] = {
    ("CenterOfMassConfig", "radius"): 2,
    ("SaddlePointConfig", "det_margin"): 1e-3,
    ("SaddlePointConfig", "max_offset"): 1.5,
    ("SaddlePointConfig", "min_abs_det"): 1e-4,
    ("MultiscaleConfig", "levels"): 2,
    ("MultiscaleConfig", "min_size"): 128,
    ("MultiscaleConfig", "refinement_radius"): 3,
    ("ChessStrategyConfig", "ring"): "canonical",
    ("DetectionParams", "nms_radius"): 2,
    ("DetectionParams", "min_cluster_size"): 2,
    ("ChessConfig", "merge_radius"): 3.0,
}


def _warn_deprecated(message: str) -> None:
    """Raise a ``DeprecationWarning`` at the line that called this package."""
    level = 1
    frame = sys._getframe(0)
    while frame.f_back is not None and (
        frame.f_globals.get("__name__", "").partition(".")[0] == "calib_targets"
    ):
        frame = frame.f_back
        level += 1
    warnings.warn(message, DeprecationWarning, stacklevel=level)


class _WarnsOnDeprecated:
    """Warns when a setting of ``_FUTURE_CONSTANTS`` gets another value, in the
    constructor or later."""

    __slots__ = ()

    # Hidden from type checkers, which allow any attribute on a class with a
    # `__setattr__`.
    if not TYPE_CHECKING:

        def __setattr__(self, name: str, value: Any) -> None:
            super().__setattr__(name, value)
            owner = type(self).__name__
            constant = _FUTURE_CONSTANTS.get((owner, name))
            if constant is None or value == constant:
                return
            # A value that went through Rust's f32, as in our sweep presets.
            if (
                isinstance(constant, float)
                and isinstance(value, float)
                and math.isclose(value, constant, rel_tol=1e-6)
            ):
                return
            # A single-scale config carries the pyramid's settings unused.
            if owner == "MultiscaleConfig" and self.kind != "pyramid":
                return
            _warn_deprecated(
                f"{owner}.{name} is deprecated: chess-corners 3.0 fixes it at "
                f"{constant!r}, and this config sets {value!r}"
            )


@dataclass(slots=True)
class CenterOfMassConfig(_WarnsOnDeprecated):
    """The ChESS detector's own subpixel localizer: the center of mass of the
    response around each peak (``ChessStrategyConfig.center_of_mass``).

    Deprecated: chess-corners 3.0 fixes ``radius`` at 2. Another value raises a
    ``DeprecationWarning``.
    """

    radius: int = 2

    def to_dict(self) -> dict[str, Any]:
        return {"radius": self.radius}

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> CenterOfMassConfig:
        return cls(radius=int(data.get("radius", 2)))


@dataclass(slots=True)
class SaddlePointConfig(_WarnsOnDeprecated):
    """Tuning of the saddle-point image refiner (:meth:`ImageRefiner.saddle_point`).

    ``radius`` stays. ``det_margin``, ``max_offset`` and ``min_abs_det`` are
    deprecated: chess-corners 3.0 fixes them at their defaults here. Another
    value raises a ``DeprecationWarning``.
    """

    radius: int = 2
    det_margin: float = 1e-3
    max_offset: float = 1.5
    min_abs_det: float = 1e-4

    def to_dict(self) -> dict[str, Any]:
        return {
            "radius": self.radius,
            "det_margin": self.det_margin,
            "max_offset": self.max_offset,
            "min_abs_det": self.min_abs_det,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> SaddlePointConfig:
        d = cls()
        return cls(
            radius=int(data.get("radius", d.radius)),
            det_margin=float(data.get("det_margin", d.det_margin)),
            max_offset=float(data.get("max_offset", d.max_offset)),
            min_abs_det=float(data.get("min_abs_det", d.min_abs_det)),
        )


# ---------------------------------------------------------------------------
# Tagged-enum helpers
# ---------------------------------------------------------------------------


@dataclass(slots=True)
class MultiscaleConfig(_WarnsOnDeprecated):
    """Coarse-to-fine pyramid configuration.

    Mirrors ``chess_corners::MultiscaleConfig``: either ``SingleScale``
    (a bare string ``"single_scale"`` on the wire) or ``Pyramid``
    carrying ``levels / min_size / refinement_radius``.

    The three numbers are deprecated: chess-corners 3.0 fixes them at 2, 128
    and 3. Another value raises a ``DeprecationWarning``, and so does
    ``pyramid()``, whose default is 3 levels: write ``pyramid(levels=2)``.
    """

    kind: str = "single_scale"
    levels: int = 3
    min_size: int = 128
    refinement_radius: int = 3

    @classmethod
    def single_scale(cls) -> MultiscaleConfig:
        """No pyramid; detect once at the input resolution."""
        return cls(kind="single_scale")

    @classmethod
    def pyramid(
        cls,
        levels: int = 3,
        min_size: int = 128,
        refinement_radius: int = 3,
    ) -> MultiscaleConfig:
        """Coarse-to-fine pyramid detection. Use ``levels=2`` and leave the
        other two out; see :class:`MultiscaleConfig`."""
        return cls(
            kind="pyramid",
            levels=int(levels),
            min_size=int(min_size),
            refinement_radius=int(refinement_radius),
        )

    def to_dict(self) -> Any:
        if self.kind == "single_scale":
            return "single_scale"
        if self.kind == "pyramid":
            return {
                "pyramid": {
                    "levels": int(self.levels),
                    "min_size": int(self.min_size),
                    "refinement_radius": int(self.refinement_radius),
                }
            }
        raise ValueError(f"unknown MultiscaleConfig kind: {self.kind!r}")

    @classmethod
    def from_dict(cls, data: Any) -> MultiscaleConfig:
        if isinstance(data, str):
            if data == "single_scale":
                return cls.single_scale()
            raise ValueError(f"unknown MultiscaleConfig variant: {data!r}")
        if isinstance(data, dict):
            if "pyramid" in data:
                payload = data["pyramid"] or {}
                return cls.pyramid(
                    levels=payload.get("levels", 3),
                    min_size=payload.get("min_size", 128),
                    refinement_radius=payload.get("refinement_radius", 3),
                )
            if "single_scale" in data:  # tolerate `{ "single_scale": null }`
                return cls.single_scale()
        raise ValueError(f"unsupported MultiscaleConfig payload: {data!r}")


@dataclass(slots=True)
class UpscaleConfig:
    """Pre-pipeline integer upscaling.

    Mirrors ``chess_corners::UpscaleConfig``: ``Disabled`` (bare string
    ``"disabled"``) or ``Fixed(factor)`` for factor in ``{2, 3, 4}``.
    Positions stay in input-image pixels. An upscaled pass reports a
    ``position_covariance`` only with an image refiner, which fits the input
    image; interpolated pixels carry correlated noise.
    """

    kind: str = "disabled"
    factor: int = 1

    @classmethod
    def disabled(cls) -> UpscaleConfig:
        """No upscaling (the default)."""
        return cls(kind="disabled", factor=1)

    @classmethod
    def fixed(cls, factor: int) -> UpscaleConfig:
        """Upscale by ``factor`` (allowed: 2, 3, 4) before detection."""
        return cls(kind="fixed", factor=int(factor))

    def to_dict(self) -> Any:
        if self.kind == "disabled":
            return "disabled"
        if self.kind == "fixed":
            return {"fixed": int(self.factor)}
        raise ValueError(f"unknown UpscaleConfig kind: {self.kind!r}")

    @classmethod
    def from_dict(cls, data: Any) -> UpscaleConfig:
        if isinstance(data, str):
            if data == "disabled":
                return cls.disabled()
            raise ValueError(f"unknown UpscaleConfig variant: {data!r}")
        if isinstance(data, dict):
            if "fixed" in data:
                return cls.fixed(int(data["fixed"]))
            if "disabled" in data:
                return cls.disabled()
        raise ValueError(f"unsupported UpscaleConfig payload: {data!r}")


class ImageRefiner:
    """The optional image-refinement stage (``ChessConfig.refiner``).

    Mirrors ``chess_corners::ImageRefiner``. The saddle-point refiner, the
    default with radius 2, fits each corner on the input image, starting from
    the integer response peak. What happens to a corner it rejects is
    ``ChessStrategyConfig.on_refiner_reject``. ``ChessConfig.refiner = None``
    leaves the refiner out: the ChESS detector then places each corner with its
    own center of mass of the response (``ChessStrategyConfig.center_of_mass``).

    .. code-block:: python

        ImageRefiner.saddle_point()
        ImageRefiner.saddle_point(SaddlePointConfig(radius=3))
    """

    __slots__ = ("kind", "saddle_point_cfg")

    def __init__(
        self,
        kind: str = "saddle_point",
        saddle_point_cfg: SaddlePointConfig | None = None,
    ) -> None:
        if kind != "saddle_point":
            raise ValueError(f"unknown ImageRefiner kind: {kind!r}")
        self.kind = kind
        self.saddle_point_cfg: SaddlePointConfig = (
            saddle_point_cfg if saddle_point_cfg is not None else SaddlePointConfig()
        )

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, ImageRefiner):
            return NotImplemented
        return self.kind == other.kind and self.saddle_point_cfg == other.saddle_point_cfg

    def __repr__(self) -> str:
        return f"ImageRefiner(kind={self.kind!r}, saddle_point_cfg={self.saddle_point_cfg!r})"

    @classmethod
    def saddle_point(cls, cfg: SaddlePointConfig | None = None) -> ImageRefiner:
        return cls(kind="saddle_point", saddle_point_cfg=cfg)

    def to_dict(self) -> dict[str, Any]:
        return {"saddle_point": self.saddle_point_cfg.to_dict()}

    @classmethod
    def from_dict(cls, data: Any) -> ImageRefiner:
        if isinstance(data, dict) and set(data) == {"saddle_point"}:
            return cls.saddle_point(SaddlePointConfig.from_dict(data["saddle_point"] or {}))
        raise ValueError(f"unsupported ImageRefiner payload: {data!r}")


# Bare-string enum constants. The Rust side uses ``#[serde(rename_all =
# "snake_case")]`` so unit variants round-trip as bare strings: callers
# pass these directly, no wrapper needed.
class ChessRing:
    """ChESS sampling ring radius selector (Rust unit-enum).

    Deprecated: chess-corners 3.0 keeps ``CANONICAL`` only, and ``BROAD`` in a
    config raises a ``DeprecationWarning``. For blurred boards lower
    ``ChessConfig.threshold`` instead.
    """

    CANONICAL = "canonical"
    BROAD = "broad"


class OnRefinerReject:
    """What a ChESS detection does with a corner the image refiner rejects
    (Rust unit-enum ``chess_corners::OnRefinerReject``).

    ``KEEP_CENTER_OF_MASS`` (the workspace default) keeps it at the ChESS
    center-of-mass position; ``DROP`` drops it. Ignored without an image
    refiner.
    """

    DROP = "drop"
    KEEP_CENTER_OF_MASS = "keep_center_of_mass"


class OrientationMethod:
    """Orientation-fit method used when building corner descriptors."""

    RING_FIT = "ring_fit"
    DISK_FIT = "disk_fit"


class Uncertainty:
    """Which position uncertainty each corner reports, and the image noise
    level that expresses it in px². An immutable value.

    Mirrors ``chess_corners::Uncertainty``. :meth:`off` (the default) reports
    no position covariance and makes no noise estimate. :meth:`propagated`
    propagates the image noise through each corner's localizer and adds a
    per-localizer systematic term; ``noise_sigma`` is the image's total pixel
    noise in gray levels (``>= 0``), or ``None`` to estimate it from each
    image (unreliable on demosaiced or JPEG input — supply it there). Corner
    positions are identical under both.

    Deprecated: :meth:`propagated` raises a ``DeprecationWarning``, and
    chess-corners 3.0 removes the covariance, which does not tell accurate
    corners from inaccurate ones. To weight corners, use one constant for all
    of them.

    .. code-block:: python

        Uncertainty.off()
        Uncertainty.propagated()                 # estimate per image
        Uncertainty.propagated(noise_sigma=1.2)  # known sensor noise
    """

    __slots__ = ("kind", "noise_sigma")

    def __init__(self, kind: str = "off", noise_sigma: float | None = None) -> None:
        if kind not in ("off", "propagated"):
            raise ValueError(f"unknown Uncertainty kind: {kind!r}")
        if kind == "off" and noise_sigma is not None:
            raise ValueError(
                "Uncertainty.off() takes no noise level; use "
                "Uncertainty.propagated(noise_sigma=...)"
            )
        if noise_sigma is not None:
            noise_sigma = float(noise_sigma)
            if not math.isfinite(noise_sigma) or noise_sigma < 0.0:
                raise ValueError(
                    f"noise_sigma must be finite and >= 0; got {noise_sigma!r}"
                )
        object.__setattr__(self, "kind", kind)
        object.__setattr__(self, "noise_sigma", noise_sigma)
        if kind == "propagated":
            _warn_deprecated(
                "the position covariance is deprecated, and chess-corners 3.0 "
                "removes it: to weight corners, use one constant for all of them"
            )

    def __setattr__(self, name: str, value: Any) -> None:
        raise AttributeError("Uncertainty is immutable; build a new value")

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Uncertainty):
            return NotImplemented
        return self.kind == other.kind and self.noise_sigma == other.noise_sigma

    def __hash__(self) -> int:
        return hash((self.kind, self.noise_sigma))

    def __repr__(self) -> str:
        if self.kind == "off":
            return "Uncertainty.off()"
        return f"Uncertainty.propagated(noise_sigma={self.noise_sigma!r})"

    @classmethod
    def off(cls) -> Uncertainty:
        return cls("off")

    @classmethod
    def propagated(cls, noise_sigma: float | None = None) -> Uncertainty:
        return cls("propagated", noise_sigma)

    def to_dict(self) -> Any:
        if self.kind == "off":
            return "off"
        noise: Any = "estimate" if self.noise_sigma is None else {"known": self.noise_sigma}
        return {"propagated": {"noise": noise}}

    @classmethod
    def from_dict(cls, data: Any) -> Uncertainty:
        if data == "off":
            return cls.off()
        if isinstance(data, dict) and set(data) == {"propagated"}:
            body = data["propagated"]
            if isinstance(body, dict) and set(body) == {"noise"}:
                noise = body["noise"]
                if noise == "estimate":
                    return cls.propagated()
                if isinstance(noise, dict) and set(noise) == {"known"}:
                    return cls.propagated(noise_sigma=float(noise["known"]))
        if data == "propagated":
            raise ValueError(
                'the 1.x uncertainty string "propagated" is gone in chess-corners '
                '2.0: write {"propagated": {"noise": "estimate"}} '
                "(Uncertainty.propagated())"
            )
        raise ValueError(f"unsupported Uncertainty payload: {data!r}")


# ---------------------------------------------------------------------------
# ChessStrategyConfig (nested under DetectionStrategy.chess)
# ---------------------------------------------------------------------------


@dataclass(slots=True)
class ChessStrategyConfig(_WarnsOnDeprecated):
    """ChESS detector strategy payload.

    Mirrors the *narrower* ``chess_corners::ChessConfig`` (the
    strategy-specific subset). Sits under ``DetectionStrategy.chess`` /
    the top-level :class:`ChessConfig` ``strategy`` field. The
    user-facing ``ChessConfig`` Python class corresponds to Rust's
    ``DetectorConfig`` (this whole tree).

    ``on_refiner_reject`` stays. ``ring`` and ``center_of_mass`` are deprecated;
    see :class:`ChessRing` and :class:`CenterOfMassConfig`.
    """

    ring: str = ChessRing.CANONICAL
    #: The ChESS detector's own subpixel localizer. An image refiner
    #: (``ChessConfig.refiner``) replaces it.
    center_of_mass: CenterOfMassConfig = field(default_factory=CenterOfMassConfig)
    #: What happens to a corner the image refiner rejects — an
    #: :class:`OnRefinerReject` value. Ignored without an image refiner.
    on_refiner_reject: str = OnRefinerReject.KEEP_CENTER_OF_MASS

    def to_dict(self) -> dict[str, Any]:
        data: dict[str, Any] = {
            "ring": self.ring,
            "center_of_mass": self.center_of_mass.to_dict(),
        }
        # `drop` is the Rust default and serializes as an absent key.
        if self.on_refiner_reject != OnRefinerReject.DROP:
            data["on_refiner_reject"] = self.on_refiner_reject
        return data

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> ChessStrategyConfig:
        d = cls()
        _reject_moved_detection_keys(data)
        if "refiner" in data:
            raise ValueError(
                "ChessStrategyConfig received 'refiner', which moved in "
                "chess-corners 2.0: the center-of-mass tuning is now "
                "strategy.chess.center_of_mass, and an image refiner is the "
                "top-level ChessConfig(refiner=ImageRefiner.saddle_point())."
            )
        _reject_unknown_keys(
            "ChessStrategyConfig", data, {"ring", "center_of_mass", "on_refiner_reject"}
        )
        # An absent key is the Rust default, `drop`.
        on_reject = data.get("on_refiner_reject", OnRefinerReject.DROP)
        if on_reject not in (OnRefinerReject.DROP, OnRefinerReject.KEEP_CENTER_OF_MASS):
            raise ValueError(f"unknown on_refiner_reject: {on_reject!r}")
        return cls(
            ring=data.get("ring", d.ring),
            center_of_mass=CenterOfMassConfig.from_dict(
                data.get("center_of_mass", d.center_of_mass.to_dict())
            ),
            on_refiner_reject=on_reject,
        )


_MOVED_DETECTION_KEYS = frozenset({"nms_radius", "min_cluster_size"})


def _reject_unknown_keys(owner: str, data: dict[str, Any], known: set[str]) -> None:
    """Reject keys the Rust config does not have, as its serde does.

    Silently dropping one would leave a caller believing a setting took
    effect when it did not.
    """
    unknown = set(data) - known
    if unknown:
        raise ValueError(f"{owner} has no keys {sorted(unknown)!r}")


def _reject_moved_detection_keys(data: dict[str, Any]) -> None:
    """Fail loudly on knobs that moved out of the strategy payload.

    ``nms_radius`` / ``min_cluster_size`` used to live here. chess-corners
    1.0 moved them onto the shared :class:`DetectionParams`, honoured by both
    strategies. Silently dropping them would leave a caller believing a tuning
    change took effect when it did not.
    """
    moved = _MOVED_DETECTION_KEYS.intersection(data)
    if moved:
        raise ValueError(
            f"ChessStrategyConfig received keys that moved in chess-corners "
            f"1.0: {sorted(moved)!r}. They are now shared detection knobs — "
            f"pass them as ChessConfig(detection=DetectionParams(...)) "
            f"instead of nesting them under strategy.chess."
        )


class DetectionStrategy:
    """Top-level detector dispatch — ChESS only on the Python side today.

    The Rust ``chess_corners::DetectionStrategy`` also supports a
    ``Radon`` variant; PuzzleBoard / ChArUco / chessboard detection
    funnels everything through the ChESS strategy, so the Python
    binding exposes only that. Use :meth:`DetectionStrategy.chess` to
    construct.

    The wire shape matches Rust's externally-tagged enum: ChESS variants
    serialise to ``{"chess": <ChessStrategyConfig>}``.

    This is intentionally not a ``@dataclass``: the convenience
    classmethod ``chess(...)`` would collide with a same-named slot
    under ``slots=True``. The two attributes that matter — ``kind`` and
    the nested chess strategy (``chess_config``) — are still ergonomic
    to access.
    """

    __slots__ = ("kind", "chess_config")

    def __init__(
        self,
        kind: str = "chess",
        chess_config: ChessStrategyConfig | None = None,
    ) -> None:
        self.kind = kind
        self.chess_config: ChessStrategyConfig = (
            chess_config if chess_config is not None else ChessStrategyConfig()
        )

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, DetectionStrategy):
            return NotImplemented
        return self.kind == other.kind and self.chess_config == other.chess_config

    def __repr__(self) -> str:
        return (
            f"DetectionStrategy(kind={self.kind!r}, "
            f"chess_config={self.chess_config!r})"
        )

    @classmethod
    def chess(
        cls, cfg: ChessStrategyConfig | None = None
    ) -> DetectionStrategy:
        return cls(kind="chess", chess_config=cfg)

    def to_dict(self) -> dict[str, Any]:
        if self.kind == "chess":
            return {"chess": self.chess_config.to_dict()}
        raise ValueError(f"unsupported DetectionStrategy kind: {self.kind!r}")

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> DetectionStrategy:
        if not isinstance(data, dict):
            raise ValueError(
                f"DetectionStrategy must be a dict; got {type(data).__name__}"
            )
        if "chess" in data:
            return cls.chess(
                ChessStrategyConfig.from_dict(data.get("chess") or {})
            )
        if "radon" in data:
            raise ValueError(
                "DetectionStrategy.radon is not exposed via the Python "
                "binding; calib-targets always uses the ChESS strategy."
            )
        raise ValueError(
            f"DetectionStrategy dict must carry 'chess'; got keys {list(data)!r}"
        )


# ---------------------------------------------------------------------------
# DetectionParams — shared NMS / clustering knobs (Rust ``DetectionParams``)
# ---------------------------------------------------------------------------


@dataclass(slots=True)
class DetectionParams(_WarnsOnDeprecated):
    """Shared non-maximum-suppression and peak-clustering thresholds.

    Mirrors ``chess_corners::DetectionParams``. Both detector strategies
    honour these. Before chess-corners 1.0 the two knobs were duplicated on
    each strategy payload (``strategy.chess.nms_radius`` etc.); they now live
    once, here, as a top-level ``detection`` object.

    Deprecated: chess-corners 3.0 fixes both at 2. Another value raises a
    ``DeprecationWarning``.
    """

    nms_radius: int = 2
    min_cluster_size: int = 2

    def to_dict(self) -> dict[str, Any]:
        return {
            "nms_radius": int(self.nms_radius),
            "min_cluster_size": int(self.min_cluster_size),
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> DetectionParams:
        d = cls()
        return cls(
            nms_radius=int(data.get("nms_radius", d.nms_radius)),
            min_cluster_size=int(data.get("min_cluster_size", d.min_cluster_size)),
        )


# ---------------------------------------------------------------------------
# Top-level ChessConfig — the Python name for Rust ``DetectorConfig``.
# ---------------------------------------------------------------------------


_OLD_FLAT_FIELDS = frozenset(
    {
        "detector_mode",
        "descriptor_mode",
        "threshold_mode",
        "threshold_value",
        "descriptor_ring",
        "pyramid_levels",
        "pyramid_min_size",
        "refinement_radius",
    }
)


def _threshold_from_wire(value: Any) -> float:
    """Coerce the wire threshold to a float, rejecting the pre-1.0 enum shape.

    Before chess-corners 1.0 the threshold was a tagged enum serialised as
    ``{"absolute": v}`` / ``{"relative": f}``. Accepting such a dict silently
    (e.g. by taking whichever value is present) would be wrong for
    ``relative``: ChESS no longer *has* a relative mode, so there is no
    faithful translation and any guess would quietly change how many corners
    a stored config accepts.
    """
    if isinstance(value, dict):
        raise ValueError(
            "ChessConfig.threshold received the pre-1.0 tagged-enum shape "
            f"({value!r}). chess-corners 1.0 made it a plain number: the "
            "ChESS strategy reads it as an absolute floor on the raw "
            "response, Radon as a fraction of the per-frame maximum. "
            "Replace {'absolute': v} with v. There is no ChESS equivalent "
            "of {'relative': f} — pick an absolute floor (the workspace "
            "default is 15.0)."
        )
    return float(value)



@dataclass(slots=True)
class ChessConfig(_WarnsOnDeprecated):
    """High-level ChESS-detector configuration.

    Mirrors ``chess_corners::DetectorConfig`` 1:1 on the wire (serde
    JSON shape). The Python class keeps the user-facing
    ``ChessConfig`` name across the chess-corners 0.8 → 0.10 migration
    so existing imports keep working; the *fields* are different.

    Defaults match
    ``calib_targets::detect::default_chess_config()`` — a single-scale
    ChESS strategy with an absolute threshold of ``15.0``, no upscaling,
    ring-fit orientation, a 3.0-pixel merge radius, and the saddle-point
    refiner with radius 2, which keeps the center-of-mass position of a corner
    it rejects. The threshold is
    a small noise floor that keeps the topological pipeline from drowning
    in weak responses (chosen by sweeping the public testdata regression
    set; see ``crates/calib-targets/examples/threshold_sweep.rs``).

    Since chess-corners 1.0 ``threshold`` is a plain number, not a tagged
    enum: the ChESS strategy reads it as an absolute floor on the raw
    response, Radon as a fraction of the per-frame maximum. There is no
    longer a relative mode for ChESS.

    Pre-blur preprocessing is not carried on this struct; apply any
    Gaussian blur to the input image yourself (e.g. via
    ``scipy.ndimage.gaussian_filter`` or ``cv2.GaussianBlur``) before
    calling the ``detect_*`` entry points.

    Example:

    .. code-block:: python

        # Default (absolute 15.0):
        cfg = ChessConfig()

        # The ChESS threshold only binds above the chessboard detector's
        # own floor (ChessboardParams.min_corner_strength, default 33);
        # lower that floor for weak corners. Raise this one to discard
        # weak responses before the corner refiner runs:
        cfg = ChessConfig(threshold=40.0)

        # Coarse-to-fine multiscale for large frames:
        cfg = ChessConfig(multiscale=MultiscaleConfig.pyramid(levels=2))

        # Pre-pipeline upscale for tiny markers:
        cfg = ChessConfig(upscale=UpscaleConfig.fixed(2))

        # Center of mass instead of the saddle-point image refiner (strongly
        # blurred ChArUco boards):
        cfg = ChessConfig(refiner=None)

    Deprecated, because chess-corners 3.0 removes them: ``detection``,
    ``merge_radius`` (fixed at 3.0), ``uncertainty``, and the settings that
    :class:`MultiscaleConfig`, :class:`SaddlePointConfig` and
    :class:`ChessStrategyConfig` name. Setting another value than the one that
    stays raises a ``DeprecationWarning``; the defaults do not.
    """

    strategy: DetectionStrategy = field(default_factory=DetectionStrategy.chess)
    threshold: float = 15.0
    detection: DetectionParams = field(default_factory=DetectionParams)
    multiscale: MultiscaleConfig = field(
        default_factory=lambda: MultiscaleConfig.single_scale()
    )
    upscale: UpscaleConfig = field(default_factory=lambda: UpscaleConfig.disabled())
    #: ``None`` skips the per-corner axis fit entirely (Rust
    #: ``Option<OrientationMethod>``); every descriptor then carries no axes.
    orientation_method: str | None = OrientationMethod.RING_FIT
    #: Deprecated: chess-corners 3.0 fixes it at 3.0.
    merge_radius: float = 3.0
    #: Image-refinement stage: the saddle-point refiner by default, or
    #: ``None`` for the ChESS center of mass. :meth:`from_dict` reads an
    #: absent key as ``None``, as Rust does.
    refiner: ImageRefiner | None = field(default_factory=ImageRefiner.saddle_point)
    #: Which position uncertainty each corner reports — an
    #: :class:`Uncertainty` value. Off by default. Deprecated.
    uncertainty: Uncertainty = field(default_factory=Uncertainty.off)

    def to_dict(self) -> dict[str, Any]:
        return {
            "strategy": self.strategy.to_dict(),
            "threshold": float(self.threshold),
            "detection": self.detection.to_dict(),
            "multiscale": self.multiscale.to_dict(),
            "upscale": self.upscale.to_dict(),
            "orientation_method": self.orientation_method,
            "merge_radius": float(self.merge_radius),
            "refiner": None if self.refiner is None else self.refiner.to_dict(),
            "uncertainty": self.uncertainty.to_dict(),
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> ChessConfig:
        if not isinstance(data, dict):
            raise ValueError(
                f"ChessConfig.from_dict expects a dict; got {type(data).__name__}"
            )
        # Catch the pre-0.10 flat shape explicitly so the user gets a clear
        # migration error instead of a baffling "missing 'strategy'".
        flat_hits = _OLD_FLAT_FIELDS.intersection(data)
        new_hits = {"strategy", "multiscale", "upscale", "detection"}.intersection(data)
        if flat_hits and not new_hits:
            raise ValueError(
                "ChessConfig.from_dict received the pre-0.10 flat shape "
                f"(keys: {sorted(flat_hits)!r}). The chess-corners 0.10 "
                "migration replaced these with a tagged-enum tree: pass "
                "a plain number for the threshold, "
                "`MultiscaleConfig.pyramid(...)` for pyramid "
                "settings, `UpscaleConfig.fixed(k)` for pre-pipeline "
                "upscaling, and `ImageRefiner.saddle_point(...)` for the "
                "refiner. See README and CHANGELOG."
            )
        if "noise_sigma" in data:
            raise ValueError(
                "ChessConfig received 'noise_sigma', which moved in "
                "chess-corners 2.0 into the uncertainty setting: "
                "ChessConfig(uncertainty=Uncertainty.propagated(noise_sigma=...))."
            )
        _reject_unknown_keys(
            "ChessConfig",
            data,
            {
                "strategy",
                "threshold",
                "detection",
                "multiscale",
                "upscale",
                "orientation_method",
                "merge_radius",
                "refiner",
                "uncertainty",
            },
        )
        d = cls()
        refiner = data.get("refiner")
        return cls(
            strategy=DetectionStrategy.from_dict(
                data.get("strategy", d.strategy.to_dict())
            ),
            threshold=_threshold_from_wire(data.get("threshold", d.threshold)),
            detection=DetectionParams.from_dict(
                data.get("detection", d.detection.to_dict())
            ),
            multiscale=MultiscaleConfig.from_dict(
                data.get("multiscale", d.multiscale.to_dict())
            ),
            upscale=UpscaleConfig.from_dict(data.get("upscale", d.upscale.to_dict())),
            orientation_method=data.get("orientation_method", d.orientation_method),
            merge_radius=float(data.get("merge_radius", d.merge_radius)),
            refiner=None if refiner is None else ImageRefiner.from_dict(refiner),
            uncertainty=Uncertainty.from_dict(
                data.get("uncertainty", d.uncertainty.to_dict())
            ),
        )

# ---------------------------------------------------------------------------
# Chessboard detection params
# ---------------------------------------------------------------------------


@dataclass(slots=True)
class AxisClusterCenters:
    """Two global grid-axis directions for the topological pre-Delaunay gate.

    Mirrors ``projective_grid::TopologicalParams.axis_cluster_centers``.
    Both fields are in
    ``[0, π)`` and ordered ``theta0 < theta1``. Construct directly when
    you have an unbiased estimate; the chessboard detector's topological
    dispatch path supplies these from its own ``cluster_axes`` so callers
    of ``detect_chessboard`` rarely need to set this manually.
    """

    theta0: float
    theta1: float

    def to_dict(self) -> dict[str, Any]:
        return {"theta0": self.theta0, "theta1": self.theta1}

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> AxisClusterCenters:
        return cls(theta0=data["theta0"], theta1=data["theta1"])


@dataclass(slots=True)
class TopologicalParams:
    """Tuning knobs for ``projective_grid::detect_grid_all``.

    Defaults match the Rust workspace defaults in
    ``crates/projective-grid/src/detect/square/topological/mod.rs`` and have
    been co-tuned against internal regression sets covering both chessboard
    and PuzzleBoard captures.
    """

    axis_align_tol_rad: float = 0.2617993877991494  # 15°
    max_axis_sigma_rad: float = 0.6
    opposing_edge_ratio_max: float = 10.0
    min_quads_per_component: int = 1
    axis_cluster_centers: "AxisClusterCenters | None" = None
    cluster_axis_tol_rad: float = 0.2792526803190927  # 16°
    edge_length_min_rel: float = 0.0
    edge_length_max_rel: float = 1.8
    min_corners_for_component: int = 4

    def to_dict(self) -> dict[str, Any]:
        return {
            "axis_align_tol_rad": self.axis_align_tol_rad,
            "max_axis_sigma_rad": self.max_axis_sigma_rad,
            "opposing_edge_ratio_max": self.opposing_edge_ratio_max,
            "min_quads_per_component": self.min_quads_per_component,
            "axis_cluster_centers": (
                self.axis_cluster_centers.to_dict()
                if self.axis_cluster_centers is not None
                else None
            ),
            "cluster_axis_tol_rad": self.cluster_axis_tol_rad,
            "edge_length_min_rel": self.edge_length_min_rel,
            "edge_length_max_rel": self.edge_length_max_rel,
            "min_corners_for_component": self.min_corners_for_component,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> TopologicalParams:
        d = cls()
        centers = data.get("axis_cluster_centers", None)
        return cls(
            axis_align_tol_rad=data.get("axis_align_tol_rad", d.axis_align_tol_rad),
            max_axis_sigma_rad=data.get("max_axis_sigma_rad", d.max_axis_sigma_rad),
            opposing_edge_ratio_max=data.get(
                "opposing_edge_ratio_max",
                data.get("edge_ratio_max", d.opposing_edge_ratio_max),
            ),
            min_quads_per_component=data.get(
                "min_quads_per_component", d.min_quads_per_component
            ),
            axis_cluster_centers=(
                AxisClusterCenters.from_dict(centers) if centers is not None else None
            ),
            cluster_axis_tol_rad=data.get(
                "cluster_axis_tol_rad", d.cluster_axis_tol_rad
            ),
            edge_length_min_rel=data.get(
                "edge_length_min_rel",
                data.get("quad_edge_min_rel", d.edge_length_min_rel),
            ),
            edge_length_max_rel=data.get(
                "edge_length_max_rel",
                data.get("quad_edge_max_rel", d.edge_length_max_rel),
            ),
            min_corners_for_component=data.get(
                "min_corners_for_component", d.min_corners_for_component
            ),
        )


@dataclass(slots=True)
class LocalMergeParams:
    """Tuning knobs for the shared local-geometry component merger.

    Mirrors ``projective_grid::shared::merge::LocalMergeParams``. Defaults
    match the Rust ``LocalMergeParams::default()`` impl exactly.
    """

    position_tol_rel: float = 0.20
    cell_size_ratio_tol: float = 0.20
    min_overlap: int = 2
    max_components: int = 4

    def to_dict(self) -> dict[str, Any]:
        return {
            "position_tol_rel": self.position_tol_rel,
            "cell_size_ratio_tol": self.cell_size_ratio_tol,
            "min_overlap": self.min_overlap,
            "max_components": self.max_components,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> LocalMergeParams:
        d = cls()
        return cls(
            position_tol_rel=float(data.get("position_tol_rel", d.position_tol_rel)),
            cell_size_ratio_tol=float(
                data.get("cell_size_ratio_tol", d.cell_size_ratio_tol)
            ),
            min_overlap=int(data.get("min_overlap", d.min_overlap)),
            max_components=int(data.get("max_components", d.max_components)),
        )


# Names of the advanced (opt-in, unstable) scalar tuning knobs that the Python
# ``ChessboardParams`` dataclass carries flat for ergonomics but serialises
# under the nested ``"advanced"`` block (matching Rust's
# ``DetectorParams.advanced: Option<Box<ChessboardAdvancedTuning>>``). The two advanced
# struct knobs (``topological`` / ``component_merge``) are emitted separately.
# The three stable fields (``min_labeled_corners`` / ``max_components`` /
# ``min_corner_strength``) stay at the top level. The order here matches the
# Rust ``ChessboardAdvancedTuning`` field declaration order. Every field of the Rust
# struct MUST appear (either here or as one of the two struct knobs): the Rust
# ``ChessboardAdvancedTuning`` has no serde defaults, so an omitted field fails to
# deserialize with ``missing field ...``.
_ADVANCED_SCALAR_FIELDS = (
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
)


@dataclass(slots=True)
class ChessboardParams:
    """Chessboard detection parameters.

    Mirrors ``calib_targets_chessboard::ChessboardParams``. The fields are kept
    flat on this dataclass for ergonomics, but on the wire they split into a
    **stable core** plus an opt-in, unstable ``advanced`` block — matching the
    Rust struct, where the advanced knobs live behind
    ``DetectorParams.advanced``.

    Stable core (top-level keys, covered by semver):
    ``min_labeled_corners``, ``max_components``, ``min_corner_strength``.

    Everything else (``cluster_tol_deg``, ``attach_axis_tol_deg``,
    ``enable_final_edge_shape_check``, ``topological``, ``component_merge``, …)
    is an **advanced** knob. :meth:`to_dict` nests these under ``"advanced"``
    and :meth:`from_dict` reads them back from there. The advanced knobs are
    NOT covered by semver and may change between minor versions — leave them at
    their defaults unless a specific input fails.

    The serialized ``"advanced"`` block is always **complete**: the Rust
    ``ChessboardAdvancedTuning`` has no serde defaults, so every knob must be present.
    :meth:`to_dict` emits every field of the Rust struct.

    The ChESS corner detector config is *not* embedded here — the Rust facade
    uses ``default_chess_config()`` for chessboard detection. Pass a
    ``chess_cfg`` argument separately to ``detect_chessboard`` if you need to
    override it. The ``chess`` field is a Python-side convenience carrier so
    external pipelines can keep ChESS + chessboard params together on one
    object; it is **not** part of the ``DetectorParams`` wire shape (the Rust
    detector reads its ChESS config separately and rejects an unknown
    ``"chess"`` key under ``#[serde(deny_unknown_fields)]``), so it is not
    emitted by :meth:`to_dict`.
    """

    # --- Stable core --------------------------------------------------------
    min_corner_strength: float = 33.0
    min_labeled_corners: int = 8
    max_components: int = 3
    # --- Advanced (opt-in, unstable; serialised under "advanced") ----------
    topological: TopologicalParams = field(default_factory=TopologicalParams)
    component_merge: LocalMergeParams = field(default_factory=LocalMergeParams)
    # prefilter
    # cluster_axes
    num_bins: int = 90
    max_iters_2means: int = 10
    cluster_tol_deg: float = 12.0
    cluster_sigma_k: float = 0.0
    peak_min_separation_deg: float = 60.0
    min_peak_weight_fraction: float = 0.02
    # recall boosters (grow / line extrapolation)
    attach_search_rel: float = 0.35
    attach_axis_tol_deg: float = 15.0
    attach_ambiguity_factor: float = 1.5
    step_tol: float = 0.25
    edge_axis_tol_deg: float = 15.0
    enable_weak_cluster_rescue: bool = True
    weak_cluster_tol_deg: float = 18.0
    max_booster_iters: int = 5
    enable_geometry_only_recovery: bool = True
    geometry_recovery_tol_rel: float = 0.15
    # mandatory final geometry check
    geometry_check_line_tol_rel: float = 0.45
    geometry_check_local_h_tol_rel: float = 0.6
    line_min_members: int = 3
    validate_step_aware: bool = False
    enable_final_edge_shape_check: bool = True

    def _advanced_to_dict(self) -> dict[str, Any]:
        advanced: dict[str, Any] = {
            "topological": self.topological.to_dict(),
            "component_merge": self.component_merge.to_dict(),
        }
        for name in _ADVANCED_SCALAR_FIELDS:
            advanced[name] = getattr(self, name)
        return advanced

    def to_dict(self) -> dict[str, Any]:
        return {
            "min_corner_strength": self.min_corner_strength,
            "min_labeled_corners": self.min_labeled_corners,
            "max_components": self.max_components,
            "advanced": self._advanced_to_dict(),
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> ChessboardParams:
        d = cls()
        # Advanced knobs live under "advanced" (current shape). Tolerate a
        # flat top-level layout too, so configs written before the
        # stable/advanced split keep deserialising.
        advanced = data.get("advanced")
        if not isinstance(advanced, dict):
            advanced = data
        kwargs: dict[str, Any] = {
            "min_corner_strength": data.get(
                "min_corner_strength", d.min_corner_strength
            ),
            "min_labeled_corners": data.get(
                "min_labeled_corners", d.min_labeled_corners
            ),
            "max_components": data.get("max_components", d.max_components),
            "topological": TopologicalParams.from_dict(
                advanced.get("topological", {})
            ),
            "component_merge": LocalMergeParams.from_dict(
                advanced.get("component_merge", {})
            ),
        }
        for name in _ADVANCED_SCALAR_FIELDS:
            kwargs[name] = advanced.get(name, getattr(d, name))
        return cls(**kwargs)

    @classmethod
    def sweep_default(cls) -> list[ChessboardParams]:
        """Three-config sweep preset: default + tighter + looser tolerances.

        Thin delegator to Rust ``ChessboardParams::sweep_default``. All three
        configs preserve the detector's precision-by-construction invariants;
        only the recall-affecting grid-graph angular tolerances
        (``cluster_tol_deg`` / ``attach_axis_tol_deg``) vary.

        Pass the list straight to
        :func:`calib_targets.detect_chessboard_best`.
        """
        return [cls.from_dict(cfg) for cfg in _core.chessboard_sweep_default()]


# ---------------------------------------------------------------------------
# ChArUco detection params
# ---------------------------------------------------------------------------


@dataclass(slots=True)
class CharucoBoardSpec:
    rows: int
    cols: int
    cell_size: float
    marker_size_rel: float
    dictionary: DictionaryName
    marker_layout: MarkerLayout = MarkerLayout.OPENCV_CHARUCO
    #: Black border cells around each marker payload, as printed (OpenCV's
    #: ``borderBits``). Must match the board; the detector samples
    #: ``marker_size + 2 * border_bits`` cells per marker.
    border_bits: int = 1

    def to_dict(self) -> dict[str, Any]:
        return {
            "rows": self.rows,
            "cols": self.cols,
            "cell_size": self.cell_size,
            "marker_size_rel": self.marker_size_rel,
            "dictionary": self.dictionary,
            "marker_layout": self.marker_layout.value,
            "border_bits": self.border_bits,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> CharucoBoardSpec:
        return cls(
            rows=data["rows"],
            cols=data["cols"],
            cell_size=data["cell_size"],
            marker_size_rel=data["marker_size_rel"],
            dictionary=data["dictionary"],
            marker_layout=MarkerLayout(data.get("marker_layout", "opencv_charuco")),
            border_bits=int(data.get("border_bits", 1)),
        )

def _charuco_chessboard_default() -> ChessboardParams:
    params = ChessboardParams()
    params.enable_final_edge_shape_check = False
    return params


@dataclass(slots=True)
class CharucoParams:
    """ChArUco detector parameters. ``board`` is required."""

    board: CharucoBoardSpec
    chess: ChessConfig = field(default_factory=ChessConfig)
    px_per_square: float = 60.0
    chessboard: ChessboardParams = field(default_factory=_charuco_chessboard_default)
    #: Fraction of a marker bit cell ignored next to each cell edge when its
    #: value is sampled, in ``[0, 0.5)``. The marker's size and border ring
    #: come from ``board``.
    inset_frac: float = 0.06
    min_marker_inliers: int = 1
    # --- Advanced (opt-in, unstable; serialised under "advanced") -----------
    # These knobs live in Rust's ``CharucoAdvancedTuning`` behind
    # ``CharucoParams.advanced``. They are kept flat on this dataclass for
    # ergonomics but serialise under the nested ``"advanced"`` block. ``None``
    # means "leave at the Rust default", so only the knobs the caller set are
    # emitted (Rust's ``CharucoAdvancedTuning`` has serde defaults, so a
    # partial ``advanced`` object is valid).
    min_secondary_marker_inliers: int | None = None
    grid_smoothness_threshold_rel: float | None = None
    corner_validation_threshold_rel: float | None = None

    def _advanced_to_dict(self) -> dict[str, Any]:
        advanced: dict[str, Any] = {}
        if self.min_secondary_marker_inliers is not None:
            advanced["min_secondary_marker_inliers"] = self.min_secondary_marker_inliers
        if self.grid_smoothness_threshold_rel is not None:
            advanced["grid_smoothness_threshold_rel"] = self.grid_smoothness_threshold_rel
        if self.corner_validation_threshold_rel is not None:
            advanced["corner_validation_threshold_rel"] = (
                self.corner_validation_threshold_rel
            )
        return advanced

    def to_dict(self) -> dict[str, Any]:
        d: dict[str, Any] = {
            "board": self.board.to_dict(),
            "chess": self.chess.to_dict(),
            "px_per_square": self.px_per_square,
            "chessboard": self.chessboard.to_dict(),
            "inset_frac": self.inset_frac,
            "min_marker_inliers": self.min_marker_inliers,
        }
        advanced = self._advanced_to_dict()
        if advanced:
            d["advanced"] = advanced
        return d

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> CharucoParams:
        d_px = 60.0
        # Accept both "board" (current) and "charuco" (legacy Rust field name)
        board_data = data.get("board") or data.get("charuco")
        if board_data is None:
            raise ValueError("CharucoParams requires 'board' field")
        if "scan" in data:
            raise ValueError(
                "CharucoParams no longer has a 'scan' block (0.16): the marker "
                "size and border ring come from 'board'; pass the sampling "
                "inset as CharucoParams(inset_frac=...)."
            )
        # The moved knobs live under "advanced" (current shape). Tolerate a
        # flat top-level layout too, so configs written before the
        # stable/advanced split keep deserialising.
        advanced = data.get("advanced")
        if not isinstance(advanced, dict):
            advanced = data
        return cls(
            board=CharucoBoardSpec.from_dict(board_data),
            chess=(
                ChessConfig.from_dict(data["chess"]) if "chess" in data else ChessConfig()
            ),
            px_per_square=data.get("px_per_square", d_px),
            chessboard=(
                ChessboardParams.from_dict(data["chessboard"])
                if "chessboard" in data
                else _charuco_chessboard_default()
            ),
            inset_frac=float(data.get("inset_frac", 0.06)),
            # A legacy "max_hamming" key (the retired vote matcher's knob) is
            # ignored if present.
            min_marker_inliers=data.get("min_marker_inliers", 1),
            min_secondary_marker_inliers=advanced.get("min_secondary_marker_inliers"),
            grid_smoothness_threshold_rel=advanced.get("grid_smoothness_threshold_rel"),
            corner_validation_threshold_rel=advanced.get(
                "corner_validation_threshold_rel"
            ),
        )

    @classmethod
    def sweep_for_board(cls, board: CharucoBoardSpec) -> list[CharucoParams]:
        """Three-config sweep preset for the given board.

        Thin delegator to Rust ``CharucoParams::sweep_for_board``, which is
        built on ``ChessboardParams::sweep_default``: canonical, tighter and
        looser grid-build tolerances, each re-carrying the ChArUco corner
        strength floor and the ChArUco-specific edge-shape-gate override. The
        marker-decoding knobs describe the printed board rather than the
        imaging conditions, so they stay fixed across the sweep.

        Pass the list straight to :func:`calib_targets.detect_charuco_best`.
        """
        return [
            cls.from_dict(cfg)
            for cfg in _core.charuco_sweep_for_board(board.to_dict())
        ]


# Backward-compatible alias
CharucoDetectorParams = CharucoParams


# ---------------------------------------------------------------------------
# Marker board params
# ---------------------------------------------------------------------------


@dataclass(slots=True)
class MarkerCircleSpec:
    i: int
    j: int
    polarity: CirclePolarity

    def to_dict(self) -> dict[str, Any]:
        return {
            "cell": {"i": self.i, "j": self.j},
            "polarity": self.polarity.value,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> MarkerCircleSpec:
        if "cell" in data:
            cell = data["cell"]
            return cls(i=cell["i"], j=cell["j"], polarity=CirclePolarity(data["polarity"]))
        return cls(i=data["i"], j=data["j"], polarity=CirclePolarity(data["polarity"]))


def _default_marker_circles() -> tuple[MarkerCircleSpec, MarkerCircleSpec, MarkerCircleSpec]:
    # White / black / white on an L anchored at an even-parity cell, so each
    # disk contrasts with the square underneath it. Cells (3, 2) and (2, 3)
    # share a parity, so the old triple asked for two different colours on two
    # squares of the same colour: no printable board matched it.
    return (
        MarkerCircleSpec(i=2, j=2, polarity=CirclePolarity.WHITE),
        MarkerCircleSpec(i=3, j=2, polarity=CirclePolarity.BLACK),
        MarkerCircleSpec(i=3, j=3, polarity=CirclePolarity.WHITE),
    )


@dataclass(slots=True)
class MarkerBoardSpec:
    rows: int = 6
    cols: int = 8
    circles: tuple[MarkerCircleSpec, MarkerCircleSpec, MarkerCircleSpec] = field(
        default_factory=_default_marker_circles
    )
    cell_size: float | None = None
    # Printed disk diameter as a fraction of the square side. Every radius the
    # circle scorer probes is relative to this, so it is the one place the disk
    # size is stated.
    circle_diameter_rel: float = 0.5

    def to_dict(self) -> dict[str, Any]:
        d: dict[str, Any] = {
            "rows": self.rows,
            "cols": self.cols,
            "circles": [c.to_dict() for c in self.circles],
            "circle_diameter_rel": self.circle_diameter_rel,
        }
        if self.cell_size is not None:
            d["cell_size"] = self.cell_size
        return d

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> MarkerBoardSpec:
        circles_raw = data.get("circles")
        if circles_raw is not None:
            if len(circles_raw) != 3:
                raise ValueError("circles must contain exactly 3 items")
            circles = (
                MarkerCircleSpec.from_dict(circles_raw[0]),
                MarkerCircleSpec.from_dict(circles_raw[1]),
                MarkerCircleSpec.from_dict(circles_raw[2]),
            )
        else:
            circles = _default_marker_circles()
        return cls(
            rows=data.get("rows", 6),
            cols=data.get("cols", 8),
            circles=circles,
            cell_size=data.get("cell_size"),
            circle_diameter_rel=data.get("circle_diameter_rel", 0.5),
        )


# Backward-compatible alias
MarkerBoardLayout = MarkerBoardSpec


@dataclass(slots=True)
class CircleScoreParams:
    patch_size: int = 64
    ring_thickness_frac: float = 0.35
    ring_radius_mul: float = 1.6
    min_contrast: float = 10.0
    samples: int = 48
    center_search_px: int = 2

    def to_dict(self) -> dict[str, Any]:
        return {
            "patch_size": self.patch_size,
            "ring_thickness_frac": self.ring_thickness_frac,
            "ring_radius_mul": self.ring_radius_mul,
            "min_contrast": self.min_contrast,
            "samples": self.samples,
            "center_search_px": self.center_search_px,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> CircleScoreParams:
        d = cls()
        return cls(
            patch_size=data.get("patch_size", d.patch_size),
            ring_thickness_frac=data.get("ring_thickness_frac", d.ring_thickness_frac),
            ring_radius_mul=data.get("ring_radius_mul", d.ring_radius_mul),
            min_contrast=data.get("min_contrast", d.min_contrast),
            samples=data.get("samples", d.samples),
            center_search_px=data.get("center_search_px", d.center_search_px),
        )


@dataclass(slots=True)
class CircleMatchParams:
    max_candidates_per_polarity: int = 6
    # Expected circles that must agree on one board frame. Defaults to the
    # whole layout: the three circles exist only to break the board's 4-fold
    # rotational symmetry, and fewer than all three cannot do it.
    min_offset_inliers: int = 3

    def to_dict(self) -> dict[str, Any]:
        return {
            "max_candidates_per_polarity": self.max_candidates_per_polarity,
            "min_offset_inliers": self.min_offset_inliers,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> CircleMatchParams:
        d = cls()
        return cls(
            max_candidates_per_polarity=data.get(
                "max_candidates_per_polarity", d.max_candidates_per_polarity
            ),
            min_offset_inliers=data.get("min_offset_inliers", d.min_offset_inliers),
        )


@dataclass(slots=True)
class MarkerBoardParams:
    """Marker board detection parameters. Grid graph is inside ``chessboard``."""

    board: MarkerBoardSpec = field(default_factory=MarkerBoardSpec)
    chess: ChessConfig = field(default_factory=ChessConfig)
    chessboard: ChessboardParams = field(default_factory=ChessboardParams)
    circle_score: CircleScoreParams = field(default_factory=CircleScoreParams)
    match_params: CircleMatchParams = field(default_factory=CircleMatchParams)
    roi_cells: tuple[int, int, int, int] | None = None

    def to_dict(self) -> dict[str, Any]:
        d: dict[str, Any] = {
            "board": self.board.to_dict(),
            "chess": self.chess.to_dict(),
            "chessboard": self.chessboard.to_dict(),
            "circle_score": self.circle_score.to_dict(),
            "match_params": self.match_params.to_dict(),
        }
        if self.roi_cells is not None:
            d["roi_cells"] = list(self.roi_cells)
        return d

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> MarkerBoardParams:
        roi = data.get("roi_cells")
        return cls(
            board=MarkerBoardSpec.from_dict(data.get("board", {})),
            chess=(ChessConfig.from_dict(data["chess"]) if "chess" in data else ChessConfig()),
            chessboard=ChessboardParams.from_dict(data.get("chessboard", {})),
            circle_score=CircleScoreParams.from_dict(data.get("circle_score", {})),
            match_params=CircleMatchParams.from_dict(data.get("match_params", {})),
            roi_cells=tuple(roi) if roi is not None else None,  # type: ignore[arg-type]
        )

    @classmethod
    def sweep_for_board(cls, board: MarkerBoardSpec) -> list[MarkerBoardParams]:
        """Three-config sweep preset for the given board layout.

        Thin delegator to Rust ``MarkerBoardParams::sweep_for_board``, which is
        built on ``ChessboardParams::sweep_default``: default, tighter and
        looser grid-build tolerances.

        Varies exactly one axis — the shared grid-build front-end. Circle
        scoring and circle-to-layout matching stay fixed across the sweep:
        those knobs describe the printed board, not the imaging conditions, so
        sweeping them would fit per-dataset constants rather than cover a real
        degree of freedom.

        Pass the list straight to
        :func:`calib_targets.detect_marker_board_best`.
        """
        return [
            cls.from_dict(cfg)
            for cfg in _core.marker_board_sweep_for_board(board.to_dict())
        ]


# ---------------------------------------------------------------------------
# PuzzleBoard detection params
# ---------------------------------------------------------------------------

#: Rows in the master PuzzleBoard pattern (Rust ``MASTER_ROWS``).
MASTER_ROWS = 501
#: Columns in the master PuzzleBoard pattern (Rust ``MASTER_COLS``).
MASTER_COLS = 501


@dataclass(slots=True)
class PuzzleBoardSpec:
    """PuzzleBoard geometry.

    ``rows`` and ``cols`` are square counts. Inner corner count is
    ``(rows - 1) * (cols - 1)``.
    """

    rows: int
    cols: int
    cell_size: float
    origin_row: int = 0
    origin_col: int = 0

    @classmethod
    def master(cls, cell_size: float) -> PuzzleBoardSpec:
        """Declare the whole 501 x 501 master pattern, given only the cell size.

        This is the right default for detection: a PuzzleBoard identifies
        itself, so the decoder recovers where the visible fragment sits on the
        master pattern and there is no need to know which sub-rectangle was
        printed. Mirrors ``PuzzleBoardSpec::master`` on the Rust side.
        """
        return cls(rows=MASTER_ROWS, cols=MASTER_COLS, cell_size=cell_size)

    def to_dict(self) -> dict[str, Any]:
        return {
            "rows": self.rows,
            "cols": self.cols,
            "cell_size": self.cell_size,
            "origin_row": self.origin_row,
            "origin_col": self.origin_col,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzleBoardSpec:
        return cls(
            rows=int(data["rows"]),
            cols=int(data["cols"]),
            cell_size=float(data["cell_size"]),
            origin_row=int(data.get("origin_row", 0)),
            origin_col=int(data.get("origin_col", 0)),
        )


@dataclass(slots=True)
class PuzzleBoardSearchMode:
    """Strategy for recovering the master-map origin during decode.

    - ``kind="full"`` (the default) — scan every
      ``(D4, master_row, master_col)`` in the 501 × 501 master.
    - ``kind="fixed_board"`` — match observations against the declared
      board's own bit pattern (read from :class:`PuzzleBoardSpec`). Any
      partial view of that specific board decodes to the same master IDs
      a full-view decode would produce, whether that's a single camera
      seeing a fragment of a large board or several cameras each seeing a
      different fragment.
    """

    kind: str = "full"

    @classmethod
    def full(cls) -> PuzzleBoardSearchMode:
        return cls(kind="full")

    @classmethod
    def fixed_board(cls) -> PuzzleBoardSearchMode:
        return cls(kind="fixed_board")

    def to_dict(self) -> dict[str, Any]:
        if self.kind in ("full", "fixed_board"):
            return {"kind": self.kind}
        raise ValueError(f"unknown PuzzleBoardSearchMode kind: {self.kind!r}")

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzleBoardSearchMode:
        kind = str(data.get("kind", "full"))
        if kind == "full":
            return cls.full()
        if kind == "fixed_board":
            return cls.fixed_board()
        raise ValueError(f"unknown PuzzleBoardSearchMode kind: {kind!r}")


@dataclass(slots=True)
class PuzzleBoardScoringMode:
    """Strategy for ranking candidate ``(D4, origin)`` hypotheses.

    - ``kind="soft_log_likelihood"`` (the default) — per-bit soft
      log-likelihood with a best-vs-runner-up margin gate. Recommended for
      real data and cross-view consistency checks.
    - ``kind="hard_weighted"`` — legacy hard match-count ranking with a
      confidence-weighted tie-break.
    """

    kind: str = "soft_log_likelihood"

    @classmethod
    def soft_log_likelihood(cls) -> PuzzleBoardScoringMode:
        return cls(kind="soft_log_likelihood")

    @classmethod
    def hard_weighted(cls) -> PuzzleBoardScoringMode:
        return cls(kind="hard_weighted")

    def to_dict(self) -> dict[str, Any]:
        if self.kind in ("soft_log_likelihood", "hard_weighted"):
            return {"kind": self.kind}
        raise ValueError(f"unknown PuzzleBoardScoringMode kind: {self.kind!r}")

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzleBoardScoringMode:
        kind = str(data.get("kind", "soft_log_likelihood"))
        if kind == "soft_log_likelihood":
            return cls.soft_log_likelihood()
        if kind == "hard_weighted":
            return cls.hard_weighted()
        raise ValueError(f"unknown PuzzleBoardScoringMode kind: {kind!r}")


@dataclass(slots=True)
class PuzzleBoardSymmetryMode:
    """Which board orientations the decoder is allowed to consider.

    - ``kind="rotations"`` (the default) — the four 90° rotations only.
      Correct for an ordinary camera: the board may appear rotated but
      cannot appear mirrored. Also the more unique search, since the four
      mirrored hypotheses can no longer alias a correct decode into a
      rejection.
    - ``kind="rotations_and_reflections"`` — all eight dihedral transforms.
      Needed only when the optical path flips handedness (a mirror or beam
      splitter, or the image was mirrored before it reached the detector).
    """

    kind: str = "rotations"

    @classmethod
    def rotations(cls) -> PuzzleBoardSymmetryMode:
        return cls(kind="rotations")

    @classmethod
    def rotations_and_reflections(cls) -> PuzzleBoardSymmetryMode:
        return cls(kind="rotations_and_reflections")

    def to_dict(self) -> dict[str, Any]:
        if self.kind in ("rotations", "rotations_and_reflections"):
            return {"kind": self.kind}
        raise ValueError(f"unknown PuzzleBoardSymmetryMode kind: {self.kind!r}")

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzleBoardSymmetryMode:
        kind = str(data.get("kind", "rotations"))
        if kind == "rotations":
            return cls.rotations()
        if kind == "rotations_and_reflections":
            return cls.rotations_and_reflections()
        raise ValueError(f"unknown PuzzleBoardSymmetryMode kind: {kind!r}")


@dataclass(slots=True)
class PuzzleBoardDecodeConfig:
    """PuzzleBoard edge-bit decode parameters."""

    min_window: int = 7
    min_bit_confidence: float = 0.15
    max_bit_error_rate: float = 0.30
    search_all_components: bool = True
    sample_radius_rel: float = 1.0 / 6.0
    search_mode: PuzzleBoardSearchMode = field(default_factory=PuzzleBoardSearchMode.full)
    scoring_mode: PuzzleBoardScoringMode = field(
        default_factory=PuzzleBoardScoringMode.soft_log_likelihood
    )
    symmetry_mode: PuzzleBoardSymmetryMode = field(
        default_factory=PuzzleBoardSymmetryMode.rotations
    )
    # --- Advanced (opt-in, unstable; serialised under "advanced") -----------
    # These soft-scorer knobs live in Rust's ``PuzzleBoardAdvancedTuning``
    # behind ``PuzzleBoardDecodeConfig.advanced``. They are kept flat on this
    # dataclass for ergonomics but serialise under the nested ``"advanced"``
    # block.
    bit_likelihood_slope: float = 12.0
    per_bit_floor: float = -6.0
    alignment_min_margin: float = 0.02

    def to_dict(self) -> dict[str, Any]:
        return {
            "min_window": self.min_window,
            "min_bit_confidence": self.min_bit_confidence,
            "max_bit_error_rate": self.max_bit_error_rate,
            "search_all_components": self.search_all_components,
            "sample_radius_rel": self.sample_radius_rel,
            "search_mode": self.search_mode.to_dict(),
            "scoring_mode": self.scoring_mode.to_dict(),
            "symmetry_mode": self.symmetry_mode.to_dict(),
            "advanced": {
                "bit_likelihood_slope": self.bit_likelihood_slope,
                "per_bit_floor": self.per_bit_floor,
                "alignment_min_margin": self.alignment_min_margin,
            },
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzleBoardDecodeConfig:
        d = cls()
        # Soft-LL knobs live under "advanced" (current shape). Tolerate a flat
        # top-level layout too, so configs written before the stable/advanced
        # split keep deserialising.
        advanced = data.get("advanced")
        if not isinstance(advanced, dict):
            advanced = data
        return cls(
            min_window=int(data.get("min_window", d.min_window)),
            min_bit_confidence=float(
                data.get("min_bit_confidence", d.min_bit_confidence)
            ),
            max_bit_error_rate=float(data.get("max_bit_error_rate", d.max_bit_error_rate)),
            search_all_components=bool(
                data.get("search_all_components", d.search_all_components)
            ),
            sample_radius_rel=float(data.get("sample_radius_rel", d.sample_radius_rel)),
            search_mode=PuzzleBoardSearchMode.from_dict(
                data.get("search_mode", {"kind": "full"})
            ),
            scoring_mode=PuzzleBoardScoringMode.from_dict(
                data.get("scoring_mode", {"kind": "soft_log_likelihood"})
            ),
            symmetry_mode=PuzzleBoardSymmetryMode.from_dict(
                data.get("symmetry_mode", {"kind": "rotations"})
            ),
            bit_likelihood_slope=float(
                advanced.get("bit_likelihood_slope", d.bit_likelihood_slope)
            ),
            per_bit_floor=float(advanced.get("per_bit_floor", d.per_bit_floor)),
            alignment_min_margin=float(
                advanced.get("alignment_min_margin", d.alignment_min_margin)
            ),
        )


#: Backward-compatible alias. Use :class:`PuzzleBoardDecodeConfig` in new code.
DecodeConfig = PuzzleBoardDecodeConfig


@dataclass(slots=True)
class PuzzleBoardParams:
    """PuzzleBoard detector parameters. ``board`` is required."""

    board: PuzzleBoardSpec
    chess: ChessConfig = field(default_factory=ChessConfig)
    chessboard: ChessboardParams = field(default_factory=ChessboardParams)
    decode: PuzzleBoardDecodeConfig = field(default_factory=PuzzleBoardDecodeConfig)

    @classmethod
    def for_board(cls, board: PuzzleBoardSpec) -> PuzzleBoardParams:
        # The chessboard detector's defaults already handle topological grid
        # build and validate on dense puzzleboards. The only field worth
        # overriding is the
        # pre-filter `min_corner_strength` — the puzzle-piece cutout
        # pattern tends to produce a lot of weak spurious corners that
        # we can drop before clustering.
        chessboard = ChessboardParams()
        # Match the Rust `PuzzleBoardParams::for_board` floor (33.0): weakly
        # firing corners in defocused regions are grid-consistent in position
        # but pollute the frontier with false labels, and the decoder tolerates
        # missing corners far better than wrong ones.
        chessboard.min_corner_strength = 33.0
        _ = board  # board dims no longer constrain chessboard params
        return cls(board=board, chessboard=chessboard)

    @classmethod
    def sweep_for_board(cls, board: PuzzleBoardSpec) -> list[PuzzleBoardParams]:
        """Six-config sweep preset for the given board.

        Thin delegator to Rust ``PuzzleBoardParams::sweep_for_board``. The
        preset crosses the three ``ChessboardParams::sweep_default`` grid-build
        tolerance brackets (default, tighter, looser) with the two decode
        scorers: the default soft scorer at the default BER gate, then the
        legacy hard-weighted scorer at the paper's 40 % BER allowance, which
        recovers high-distortion fragments.

        Pass the list straight to
        :func:`calib_targets.detect_puzzleboard_best`.
        """
        return [
            cls.from_dict(cfg)
            for cfg in _core.puzzleboard_sweep_for_board(board.to_dict())
        ]

    def to_dict(self) -> dict[str, Any]:
        return {
            "chess": self.chess.to_dict(),
            "chessboard": self.chessboard.to_dict(),
            "board": self.board.to_dict(),
            "decode": self.decode.to_dict(),
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzleBoardParams:
        if "board" not in data:
            raise ValueError("PuzzleBoardParams requires 'board' field")
        return cls(
            board=PuzzleBoardSpec.from_dict(data["board"]),
            chess=(ChessConfig.from_dict(data["chess"]) if "chess" in data else ChessConfig()),
            chessboard=ChessboardParams.from_dict(data.get("chessboard", {})),
            decode=PuzzleBoardDecodeConfig.from_dict(data.get("decode", {})),
        )


@dataclass(slots=True)
class PuzzlePoleSpec:
    """A PuzzlePole: the PuzzleBoard pattern wrapped round a cylinder.

    ``circumference_squares`` is not a free choice — only periods that close
    seamlessly are accepted, and the cylinder's diameter follows from the
    period and the piece size rather than being an input. See
    :func:`calib_targets.supported_puzzlepole_periods`.

    ``axial_start_col`` is what makes one pole different from another: poles
    cut from disjoint column windows of the 501-column master share no corner,
    so a corner's id identifies its pole as well as its place on it. Use
    :meth:`distinct` rather than computing offsets by hand.
    """

    circumference_squares: int
    start_row: int
    axial_start_col: int
    axial_squares: int
    cell_size_mm: float

    @classmethod
    def canonical(
        cls, circumference_squares: int, axial_squares: int, cell_size_mm: float
    ) -> PuzzlePoleSpec:
        """The paper's strip for this circumference, cut from column 0.

        Mirrors Rust's ``PuzzlePoleSpec::new``. Raises :class:`ValueError` if
        the circumference has no seamless strip.
        """
        start_row = _core.puzzlepole_canonical_start_row(circumference_squares)
        if start_row is None:
            raise ValueError(
                f"{circumference_squares} pieces around the circumference is not a "
                "supported period; see supported_puzzlepole_periods()"
            )
        return cls(
            circumference_squares=circumference_squares,
            start_row=int(start_row),
            axial_start_col=0,
            axial_squares=axial_squares,
            cell_size_mm=cell_size_mm,
        )

    @classmethod
    def distinct(
        cls, circumference_squares: int, axial_squares: int, cell_size_mm: float
    ) -> list[PuzzlePoleSpec]:
        """Every pole of this shape that shares no corner with another.

        Thin delegator to Rust ``PuzzlePoleSpec::distinct_poles``: the stride is
        the pole's *corner-column* count, not its piece count, and getting that
        wrong yields poles that overlap by one column.
        """
        return [
            cls.from_dict(item)
            for item in _core.puzzlepole_distinct_poles(
                circumference_squares, axial_squares, cell_size_mm
            )
        ]

    @property
    def circumference_mm(self) -> float:
        return self.circumference_squares * self.cell_size_mm

    @property
    def diameter_mm(self) -> float:
        """Diameter of the cylinder this pole wraps. A consequence, not a knob."""
        return self.circumference_mm / math.pi

    @property
    def radius_mm(self) -> float:
        return self.diameter_mm / 2.0

    @property
    def axial_extent_mm(self) -> float:
        return self.axial_squares * self.cell_size_mm

    @property
    def axial_corner_cols(self) -> int:
        """Corner columns along the axis: one more than the piece count."""
        return self.axial_squares + 1

    def to_dict(self) -> dict[str, Any]:
        return {
            "circumference_squares": self.circumference_squares,
            "start_row": self.start_row,
            "axial_start_col": self.axial_start_col,
            "axial_squares": self.axial_squares,
            "cell_size_mm": self.cell_size_mm,
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzlePoleSpec:
        return cls(
            circumference_squares=int(data["circumference_squares"]),
            start_row=int(data["start_row"]),
            axial_start_col=int(data.get("axial_start_col", 0)),
            axial_squares=int(data["axial_squares"]),
            cell_size_mm=float(data["cell_size_mm"]),
        )


@dataclass(slots=True)
class PuzzlePoleDecodeConfig:
    """PuzzlePole edge-bit decode parameters.

    The same knobs as :class:`PuzzleBoardDecodeConfig` minus two that mean
    nothing on a cylinder, plus the one that does. ``search_mode`` is gone — a
    pole's origin space is always its own restricted rectangle, never the full
    master — and the single ``min_window`` is replaced by a *pair*, because a
    pole's two axes carry different codes: the circumference wraps at the
    period while the axial axis runs the master's 501.

    Both floors are measurements, not preferences. Lowering either admits
    placements that provably alias, and an aliased placement is a wrong corner
    id — unrecoverable downstream, where a miss is merely inconvenient.
    """

    #: Corner rows around the circumference a fragment must span.
    min_circumference_span: int = 5
    #: Corner columns along the axis a fragment must span. Cannot go below 5
    #: for a structural reason: a 4-corner axial extent yields two columns of
    #: ``map_a``, and a 3x2 block of a sub-perfect map is never unique.
    min_axial_span: int = 8
    min_bit_confidence: float = 0.15
    max_bit_error_rate: float = 0.30
    search_all_components: bool = True
    sample_radius_rel: float = 1.0 / 6.0
    scoring_mode: PuzzleBoardScoringMode = field(
        default_factory=PuzzleBoardScoringMode.soft_log_likelihood
    )
    symmetry_mode: PuzzleBoardSymmetryMode = field(
        default_factory=PuzzleBoardSymmetryMode.rotations
    )
    # --- Advanced (opt-in, unstable; serialised under "advanced") -----------
    bit_likelihood_slope: float = 12.0
    per_bit_floor: float = -6.0
    alignment_min_margin: float = 0.02

    def to_dict(self) -> dict[str, Any]:
        return {
            "min_circumference_span": self.min_circumference_span,
            "min_axial_span": self.min_axial_span,
            "min_bit_confidence": self.min_bit_confidence,
            "max_bit_error_rate": self.max_bit_error_rate,
            "search_all_components": self.search_all_components,
            "sample_radius_rel": self.sample_radius_rel,
            "scoring_mode": self.scoring_mode.to_dict(),
            "symmetry_mode": self.symmetry_mode.to_dict(),
            "advanced": {
                "bit_likelihood_slope": self.bit_likelihood_slope,
                "per_bit_floor": self.per_bit_floor,
                "alignment_min_margin": self.alignment_min_margin,
            },
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzlePoleDecodeConfig:
        d = cls()
        advanced = data.get("advanced")
        if not isinstance(advanced, dict):
            advanced = data
        return cls(
            min_circumference_span=int(
                data.get("min_circumference_span", d.min_circumference_span)
            ),
            min_axial_span=int(data.get("min_axial_span", d.min_axial_span)),
            min_bit_confidence=float(data.get("min_bit_confidence", d.min_bit_confidence)),
            max_bit_error_rate=float(data.get("max_bit_error_rate", d.max_bit_error_rate)),
            search_all_components=bool(
                data.get("search_all_components", d.search_all_components)
            ),
            sample_radius_rel=float(data.get("sample_radius_rel", d.sample_radius_rel)),
            scoring_mode=PuzzleBoardScoringMode.from_dict(
                data.get("scoring_mode", {"kind": "soft_log_likelihood"})
            ),
            symmetry_mode=PuzzleBoardSymmetryMode.from_dict(
                data.get("symmetry_mode", {"kind": "rotations"})
            ),
            bit_likelihood_slope=float(
                advanced.get("bit_likelihood_slope", d.bit_likelihood_slope)
            ),
            per_bit_floor=float(advanced.get("per_bit_floor", d.per_bit_floor)),
            alignment_min_margin=float(
                advanced.get("alignment_min_margin", d.alignment_min_margin)
            ),
        )


@dataclass(slots=True)
class PuzzlePoleParams:
    """PuzzlePole detector parameters. ``pole`` is required."""

    pole: PuzzlePoleSpec
    chess: ChessConfig = field(default_factory=ChessConfig)
    chessboard: ChessboardParams = field(default_factory=ChessboardParams)
    decode: PuzzlePoleDecodeConfig = field(default_factory=PuzzlePoleDecodeConfig)

    @classmethod
    def for_pole(cls, pole: PuzzlePoleSpec) -> PuzzlePoleParams:
        """Reasonable defaults for a given pole.

        Mirrors Rust ``PuzzlePoleParams::for_pole``, including its
        ``min_corner_strength`` floor of 33: a weakly firing corner is
        grid-consistent in position but pollutes the frontier with false
        labels, and the decoder tolerates a missing corner far better than a
        wrong one.
        """
        chessboard = ChessboardParams()
        chessboard.min_corner_strength = 33.0
        return cls(pole=pole, chessboard=chessboard)

    @classmethod
    def sweep_for_pole(cls, pole: PuzzlePoleSpec) -> list[PuzzlePoleParams]:
        """Multi-config sweep preset for the given pole.

        Thin delegator to Rust ``PuzzlePoleParams::sweep_for_pole``, so the two
        surfaces cannot explore different configuration spaces. Pass the list
        straight to :func:`calib_targets.detect_puzzlepole_best`.
        """
        return [cls.from_dict(cfg) for cfg in _core.puzzlepole_sweep_for_pole(pole.to_dict())]

    def to_dict(self) -> dict[str, Any]:
        return {
            "chess": self.chess.to_dict(),
            "chessboard": self.chessboard.to_dict(),
            "pole": self.pole.to_dict(),
            "decode": self.decode.to_dict(),
        }

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> PuzzlePoleParams:
        if "pole" not in data:
            raise ValueError("PuzzlePoleParams requires 'pole' field")
        return cls(
            pole=PuzzlePoleSpec.from_dict(data["pole"]),
            chess=(ChessConfig.from_dict(data["chess"]) if "chess" in data else ChessConfig()),
            chessboard=ChessboardParams.from_dict(data.get("chessboard", {})),
            decode=PuzzlePoleDecodeConfig.from_dict(data.get("decode", {})),
        )


__all__ = [
    # ChESS detector configuration (DetectorConfig tree).
    "CenterOfMassConfig",
    "SaddlePointConfig",
    "MultiscaleConfig",
    "UpscaleConfig",
    "ChessRing",
    "OnRefinerReject",
    "OrientationMethod",
    "ImageRefiner",
    "Uncertainty",
    "ChessStrategyConfig",
    "DetectionParams",
    "DetectionStrategy",
    "ChessConfig",
    # Chessboard pipeline.
    "ChessboardParams",
    "TopologicalParams",
    "LocalMergeParams",
    "AxisClusterCenters",
    # ChArUco / marker / puzzleboard pipelines.
    "CharucoBoardSpec",
    "CharucoParams",
    "CharucoDetectorParams",  # backward-compatible alias
    "MarkerCircleSpec",
    "MarkerBoardSpec",
    "MarkerBoardLayout",  # backward-compatible alias
    "CircleScoreParams",
    "CircleMatchParams",
    "MarkerBoardParams",
    "PuzzleBoardSpec",
    "PuzzleBoardSearchMode",
    "PuzzleBoardScoringMode",
    "PuzzleBoardSymmetryMode",
    "PuzzleBoardDecodeConfig",
    "DecodeConfig",  # backward-compatible alias
    "PuzzleBoardParams",
    "PuzzlePoleSpec",
    "PuzzlePoleDecodeConfig",
    "PuzzlePoleParams",
]
