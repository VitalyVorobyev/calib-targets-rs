# ChESS corner detection

> Front-end crate: [`chess-corners`](https://crates.io/crates/chess-corners)
> (external). This page documents the **feature-input contract** the
> workspace builds on — not an algorithm this workspace re-implements.

Every detector in the workspace starts from a cloud of **ChESS
X-junction corners** ([Bennett & Lasenby 2014](references.md#bennett2014)) — the sub-pixel saddle points where four
chessboard squares meet. Corner finding itself is out of scope here:
the workspace consumes a corner cloud and recovers structure from it.
What matters downstream is the precise *shape* of each corner, because
the [axis clustering](algo_axis_clustering.md) and
[topological grid](algo_topological_grid.md) stages read it directly.

## The per-corner contract

Each detected corner carries:

- **Sub-pixel position** — image-frame pixel coordinates, origin
  top-left, x right, y down. Not rounded to integer pixels.
- **Two undirected local axes** — `axes: [AxisEstimate; 2]`, the two
  orthogonal grid directions visible in the corner's immediate
  neighbourhood. Each `AxisEstimate` is an `angle ∈ [0, π)` plus
  `fit_std_error`, the standard error of the axis fit in radians — a
  fit-quality score, not a calibrated 1σ bound on the angle.
- **A quality scalar** — `strength`, the ChESS response magnitude.
Together these are exactly what the prefilter reads. A corner's axes are
admitted into grid construction when `strength ≥ min_corner_strength`
**and** neither axis is more uncertain than the axis-alignment tolerance
the grid builder will test it against
(`max(σ₀, σ₁) ≤ topological.axis_align_tol_rad`) — see
[the chessboard pipeline](pipeline_chessboard.md).

In the workspace's shared types this corner is
`calib_targets_core::AxisEstimate` carried on a detector-specific input
type (e.g. `calib_targets_chessboard::ChessCorner`).

## Orientation is axes-only

This is the load-bearing contract for everything downstream:

- There is **no single-orientation field**. `Corner::orientation` was
  removed workspace-wide and must never be reintroduced. The only
  orientation signal is the two-axis pair.
- The two axes are **undirected**: an angle `θ` and `θ + π` denote the
  same direction, so all axis comparisons work modulo π.
- The axes are stored in fixed slots (`axes[0]`, `axes[1]`). The slot
  ordering encodes a local parity that adjacent chessboard corners
  flip — the [topological grid finder](algo_topological_grid.md) and the
  chessboard wrapper's parity discipline both depend on it.
- A default-constructed / no-information axis carries `sigma = π` (the
  no-info sentinel) and is filtered out before it can vote.

**Circular means over axis angles** must therefore accumulate
`(cos 2θ, sin 2θ)` and halve the resulting `atan2`. Doubling the angle
wraps `θ` and `θ + π` onto the same point, so the mean is stable across
the 0°/180° seam; naive `(cos θ, sin θ)` averaging collapses to zero
when votes straddle the wrap.

## Orientation modes (DiskFit / RingFit)

The upstream detector exposes two axis-fitting modes, both still
selectable through the facade / Studio / bench:

- **`RingFit`** orders the two axis slots consistently by construction.
- **`DiskFit`** can uniformly pick the wrong antipodal dark sector,
  reversing a corner's `(axes[0], axes[1])` slot ordering relative to the
  board. The chessboard pipeline detects and repairs this globally in its
  [axis-clustering stage](algo_axis_clustering.md) (the *slot-coherence
  repair*), so a `DiskFit` swap never breaks the parity invariant.

## Choosing the corner config

`default_chess_config()` is the `DetectorConfig` of `chess-corners` that every
detector here uses unless told otherwise. It has four fields:

| Field | Default here | Change it when |
|---|---|---|
| `threshold` | `15` | Lower it for faint corners, raise it to get fewer false ones. |
| `scale` | `Full` | `Half` is faster on large images; `Double`, `Triple` and `Quadruple` find the corners of squares too small for the detector. |
| `refiner` | `SaddlePoint`, radius 2, keeps rejected corners at the center of mass | `None` for strongly blurred ChArUco boards; a larger radius for large squares. |
| `orientation` | `RingFit` | `DiskFit` for more accurate axes. The board detectors need the axes: `None` finds no board. |

Whatever the scale, positions are pixels of the input image. A refiner of your
own drops the corners it rejects, which leaves holes in the grid; to keep them
like the default does, build it with
`SaddlePoint::new(radius).with_on_reject(OnReject::KeepCenterOfMass)`. The
[chess-corners book](https://vitalyvorobyev.github.io/chess-corners-rs/book/part-02-using-the-detector.html)
explains each field.

## How accurate the corners are

The bench harness renders each family's printed board with exactly known corner
positions — 16 × 16 supersampling per pixel, Gaussian lens blur, sensor noise,
8-bit quantisation — over a grid of 80 conditions per family: 8 and 16 px cells
(ChArUco: 24 and 32 px, the smallest its markers decode at), in-plane rotation
0/8/30/45°, perspective tilt 0/30°, blur σ 0.5/1.5 px, noise σ 1/4 gray levels on
a 190-level step, and a radial-distortion level. Medians over the conditions;
**RMSE** is over corners found within 1 px with the right label.

| Family | Refiner | Detected | Recall | RMSE (px) median / worst |
|---|---|---|---|---|
| Chessboard | SaddlePoint (default) | 80 / 80 | 1.00 | 0.020 / 0.051 |
| Chessboard | none | 80 / 80 | 1.00 | 0.079 / 0.207 |
| ChArUco | SaddlePoint (default) | 78 / 80 | 0.89 | 0.028 / 0.749 |
| ChArUco | none | 78 / 80 | 0.88 | 0.138 / 0.749 |
| PuzzleBoard | SaddlePoint (default) | 61 / 80 | 0.76 | 0.057 / 0.386 |
| PuzzleBoard | none | 56 / 80 | 0.70 | 0.279 / 0.507 |
| Marker board | SaddlePoint (default) | 48 / 80 | 0.60 | 0.018 / 0.049 |
| Marker board | none | 48 / 80 | 0.60 | 0.075 / 0.209 |

**SaddlePoint** fits a quadratic surface to the 5 × 5 pixels around each corner,
and a corner the fit rejects keeps its center-of-mass position. Without a refiner
every corner stays at the center of mass of the detector's response.

- **On these renders SaddlePoint's median error is four to five times lower** on
  every family. Its worst case is not always lower: on ChArUco and PuzzleBoard
  the corners the fit rejects keep the center of mass's error.
- **The center of mass is biased by PuzzleBoard edge dots** next to each corner
  (≈ 0.3 px) and, on sharp boards rotated a few degrees, by the rotation itself
  (up to 0.2 px).
- **Recall** is lower where the board's identification needs resolution the
  image does not have: 8 px cells for marker boards and PuzzleBoards, strong blur
  at 24 px for ChArUco. The refiner changes which corners are found as well as
  where: with its center-of-mass fallback SaddlePoint finds the same ChArUco
  boards and more PuzzleBoards.
- **Marker boards decline when their circles are not resolved.** At 8 px
  cells the three disks are 4 px across, and no 8 px condition identifies the
  board: a disk must move its square's reading at least half the
  black-to-white range away from what a disk-free square of the same colour
  reads in the same image (under blur an empty square reads like a disk of its
  own colour). Every 16 px condition identifies it, under both refiners.

Every condition of every family has zero wrong labels. Reproduce with
`cargo run -p calib-targets-bench --release --bin bench -- accuracy` (full grid,
several minutes) or `-- accuracy --quick`.

Synthetic renders are ideal: perfect squares, Gaussian blur, white noise. They
favour a model-based localizer, so the default was checked on real calibration
images as well. The comparison is paired, on the same labelled corners of the
same images, with only the localizer changed, and the judge is the **held-out
reprojection error**, at corners the calibration never saw. It was measured over
several real chessboard, ChArUco and PuzzleBoard sets.

- **Sharp images: the saddle-point refiner is clearly better**, for chessboards,
  ChArUco boards and PuzzleBoards alike. That is why it is the default.
- **Blurred images: the gain shrinks.** It is small on blurred PuzzleBoards, and
  on strongly blurred ChArUco boards, whose markers sit close to the corners
  relative to the blur, the center of mass is slightly better.
  A larger fit window helps some sets and hurts others, and no rule tried
  (blur-scaled or chosen per image) was better everywhere.
- **To use the center of mass**, drop the refiner:
  `default_chess_config().without_refiner()` in Rust,
  `ChessConfig(refiner=None)` in Python, `refiner: null` in JSON and JavaScript,
  `CT_IMAGE_REFINER_NONE` in C. Check the held-out error of your own calibration
  before keeping it.

## Why the workspace stops at "corners in"

Corner *finding* is image processing; lattice *recovery* is geometry.
Keeping the boundary here lets the geometry crates stay image-free and
reusable: anything that can supply oriented point features — a different
corner detector, a blob detector with a local-orientation estimate, a
laser-dot extractor — can drive the same grid recovery. See
[The Grid Model](projective_grid.md) for the generic feature shapes.

## Cross-references

- [Axis clustering](algo_axis_clustering.md) — the first consumer of the
  dual-axis signal.
- [The Grid Model](projective_grid.md) — the generic `OrientedFeature`
  shapes ChESS corners are adapted into.
- [Conventions](conventions.md) — the coordinate / orientation
  conventions in full.
