<h1>
  <a href="https://vitavision.dev/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="book/src/img/vv-favicon-dark.svg">
      <img src="book/src/img/vv-favicon-light.svg" alt="vitavision.dev" height="48" align="left">
    </picture>
  </a>
  &nbsp;calib-targets-rs
</h1>

[![CI](https://github.com/VitalyVorobyev/calib-targets-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/VitalyVorobyev/calib-targets-rs/actions/workflows/ci.yml)
[![Security audit](https://github.com/VitalyVorobyev/calib-targets-rs/actions/workflows/audit.yml/badge.svg)](https://github.com/VitalyVorobyev/calib-targets-rs/actions/workflows/audit.yml)
[![Docs](https://github.com/VitalyVorobyev/calib-targets-rs/actions/workflows/docs.yml/badge.svg)](https://vitalyvorobyev.github.io/calib-targets-rs/)
[![MSRV](https://img.shields.io/badge/MSRV-1.91-blue.svg)](https://blog.rust-lang.org/2025/10/30/Rust-1.91.0/)

**Calibration-target detection in Rust.** Detects chessboards, ChArUco,
PuzzleBoard, PuzzlePole, and checkerboard marker boards from grayscale images.
Ships as Rust crates, Python bindings, WebAssembly bindings, and a
stable C ABI. One grid-first algorithmic core; typed result objects
per target, with a shared corner vocabulary.

![Target gallery — chessboard, ChArUco, PuzzleBoard, marker board](docs/img/target_gallery.png)

> **Status:** feature-complete. The public API is being finalised ahead of
> a stable release and may still change at minor versions.

| Target | What it is |
|---|---|
| **Chessboard** | Plain checkerboard. Detector returns labelled corner positions with `(0, 0)` rebased to the visual top-left. No markers; corners are not individually identified. |
| **ChArUco** | Chessboard with ArUco markers in white squares. Each labelled corner gets a globally-unique ID derived from the surrounding markers; partial views decode. |
| **PuzzleBoard** | Self-identifying chessboard ([Stelldinger 2024](https://arxiv.org/abs/2409.20127)) with edge-midpoint dots encoding a 501 × 501 master pattern. Any visible fragment yields the same absolute corner IDs a full-view decode would. `Full` and `FixedBoard` search modes; soft-log-likelihood evidence is available through diagnostics for downstream consistency checks. |
| **PuzzlePole** | The PuzzleBoard pattern wrapped round a cylinder ([Zach & Stelldinger 2025](https://arxiv.org/abs/2511.19448)), so the target is identifiable from a full 360°. The only family here that is not flat, and the only one whose corners carry **3-D** object points — ready for PnP, which stays with the caller. |
| **Marker board** | Plain checkerboard with three large circle markers establishing a unique origin without a dictionary. |

Full documentation: [book][book] · [API reference][api] · [getting-started tutorial][getting-started].
Upgrading from an earlier release? See the [Migration Guide](docs/migrations/0.18.0.md)
([book chapter][migration]); the [0.17.0 guide](docs/migrations/0.17.0.md) is kept
for consumers upgrading across two releases.

[book]: https://vitalyvorobyev.github.io/calib-targets-rs/book/
[api]: https://vitalyvorobyev.github.io/calib-targets-rs/api/
[getting-started]: https://vitalyvorobyev.github.io/calib-targets-rs/book/getting-started.html
[migration]: https://vitalyvorobyev.github.io/calib-targets-rs/book/migration.html

## Main ideas

- **Grid-first.** Every detector reduces to "find a chessboard grid,
  then decode anchors / dots / circles in rectified cells". The heavy
  lifting lives in [`calib-targets-chessboard`] and
  [`projective-grid`][projective-grid-readme].
- **Single grid pipeline, typed outputs.** One image-free grid builder —
  Delaunay triangulation followed by an axis-driven cell test — assembles
  the lattice for all four target families, then each detector decodes its
  own anchors / dots / circles in the rectified cells.
- **Local invariants, not global warps.** Graph construction and
  validation work on local neighbourhoods, so moderate perspective and
  radial distortion degrade gracefully without an explicit distortion
  model. Boundary extension fits a local homography around each candidate
  corner, tolerating stronger distortion.
- **Partial boards supported.** PuzzleBoard gives absolute IDs from a
  single visible fragment; ChArUco / marker boards label whatever is
  visible; and for plain chessboards `detect_chessboard_all` returns
  every connected component when occlusion splits the board.
- **Consistency diagnostics built in.** PuzzleBoard surfaces the
  chosen search / scoring mode, observed edge evidence, and
  soft-decoder margins through its diagnostics channel. The chessboard
  detector ends in a final-geometry check that drops gross mislabels and
  isolated false positives before emitting any `Detection`.
- **Multi-config sweeps.** `detect_*_best` tries three built-in presets
  and keeps the best result — no hand-tuning required for the common
  failure cases.

[`calib-targets-chessboard`]: crates/calib-targets-chessboard
[projective-grid-readme]: crates/projective-grid

## Quickstart

### Rust

```bash
cargo add calib-targets image
```

```rust,no_run
use calib_targets::chessboard::ChessboardParams;
use calib_targets::detect;
use image::ImageReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let img = ImageReader::open("board.png")?.decode()?.to_luma8();

    // The simplest call: default ChESS corner config + default detector params.
    let detection = detect::detect_chessboard(
        &detect::gray_view(&img),
        &detect::default_chess_config(),
        &ChessboardParams::default(),
    );

    match detection {
        Ok(det) => {
            println!("detected {} corners", det.corners.len());
            for c in &det.corners {
                // position: sub-pixel (x, y) in pixels; grid: (u, v) lattice index
                println!("  ({:.1}, {:.1}) -> grid ({}, {})",
                    c.position.x, c.position.y, c.grid.u, c.grid.v);
            }
        }
        // `is_not_found` separates a miss from a misuse (a bad image or config).
        Err(err) if err.is_not_found() => println!("no board detected: {err}"),
        Err(err) => return Err(err.into()),
    }
    Ok(())
}
```

If detection is unreliable on a hard image (steep angle, blur, glare), reach
for the sweep helper instead of hand-tuning. `detect_chessboard_best` runs
several parameter presets and keeps the richest result;
`ChessboardParams::sweep_default()` supplies three that bracket the
robustness/precision trade-off (balanced, tighter for clean boards, looser
for distorted views):

```rust,no_run
use calib_targets::chessboard::ChessboardParams;
use calib_targets::detect;
use image::ImageReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let img = ImageReader::open("board.png")?.decode()?.to_luma8();

    let detection = detect::detect_chessboard_best(
        &detect::gray_view(&img),
        &detect::default_chess_config(),
        &ChessboardParams::sweep_default(),
    )?;
    println!("detected {} corners", detection.corners.len());
    Ok(())
}
```

The other targets follow the same shape — `detect_charuco`,
`detect_puzzleboard`, `detect_puzzlepole`, `detect_marker_board`. Each also has a
`*_with_corners` variant for reusing one ChESS corner pass across several
target detectors, `diagnose_*` / `diagnose_*_with_corners` counterparts
(`diagnostics` feature) for per-stage rejection detail, and a `*_best`
sweep variant. Runnable examples:
[`detect_charuco`](crates/calib-targets/examples/detect_charuco.rs),
[`detect_markerboard`](crates/calib-targets/examples/detect_markerboard.rs),
[`detect_puzzleboard`](crates/calib-targets/examples/detect_puzzleboard.rs),
[`detect_puzzlepole`](crates/calib-targets/examples/detect_puzzlepole.rs).

### Python

```bash
pip install calib-targets numpy Pillow
```

```python
import numpy as np
from PIL import Image
import calib_targets as ct

image = np.asarray(Image.open("board.png").convert("L"), dtype=np.uint8)

# Simplest call — all defaults:
result = ct.detect_chessboard(image)
if result is not None:
    print(f"detected {len(result.corners)} corners")
    for c in result.corners:
        print(f"  pos={c.position} grid={c.grid}")  # position in pixels, grid = (i, j)

# If detection is unreliable, try several presets and keep the best result:
configs = [
    ct.ChessboardParams(),                       # balanced default
    ct.ChessboardParams(min_labeled_corners=12), # require a denser board
    ct.ChessboardParams(max_components=1),        # single connected grid only
]
result = ct.detect_chessboard_best(image, configs)
```

End-to-end round-trip examples per target type (generate → detect →
export to JSON) live under
[`crates/calib-targets-py/examples/`](crates/calib-targets-py/examples/) —
one runnable script per target:
`chessboard_roundtrip.py`, `charuco_roundtrip.py`,
`markerboard_roundtrip.py`, `puzzleboard_roundtrip.py`.

### WebAssembly

Browser-ready WASM bindings; try them in the
[browser demo](https://vitavision.dev/labs/calib-targets/). To run the development app
in `demo/`:

```bash
scripts/build-wasm.sh
cd demo && bun install && bun run dev
```

See [`@vitavision/calib-targets`](crates/calib-targets-wasm) on npm
(source under `crates/calib-targets-wasm/`) for the TypeScript API
and per-target snippets.

### Printable targets

Generate a target, print at 100 % scale, then detect:

```python
import calib_targets as ct
doc = ct.PrintableTargetDocument(
    target=ct.CharucoTargetSpec(
        rows=5, cols=7, square_size_mm=20.0,
        marker_size_rel=0.75, dictionary="DICT_4X4_50",
    )
)
ct.write_target_bundle(doc, "my_board/charuco_a4")  # .json + .svg + .png
```

Ready-made specs for all four target types: [`testdata/printable/`](testdata/printable).
Canonical guide: [printable-target chapter][printable-chapter].

For e-readers and grayscale displays, use `calib-targets gen-screen` or the screen mode of the [target generator](https://vitavision.dev/tools/target-generator/). Both export a native-resolution PNG and JSON with the realized calibration geometry. [Screen-target tutorial][screen-tutorial]

[screen-tutorial]: https://vitalyvorobyev.github.io/calib-targets-rs/book/tutorial_screen_target.html
[printable-chapter]: https://vitalyvorobyev.github.io/calib-targets-rs/book/printable.html

## Detection results

Each detector returns a typed result; its corners share a common vocabulary.
A chessboard corner (`ChessboardCorner`) carries:

- **`position`** — sub-pixel `(x, y)` in **pixels** (image origin top-left).
- **`grid`** — integer lattice index `Coord { u, v }` (`u` increases
  right, `v` down), rebased so the top-left visible corner is `(0, 0)`.
- **`score`** — corner quality.

ChArUco, PuzzleBoard, and marker corners add an `id` (a globally unique
corner identifier) and a `target_position` (the corner's location on the
physical board, in millimetres) once the board is aligned. The book chapter
[Understanding Results][output] documents exactly when each optional field
is populated; the [API reference][api] lists every result type and field.

[output]: https://vitalyvorobyev.github.io/calib-targets-rs/book/output.html

## Limitations

- **One target instance per image.** Multiple simultaneous boards are
  not disambiguated; the largest detection wins, or none.
- **Pinhole-ish optics only.** Moderate perspective and moderate radial
  distortion are handled; fisheye and extreme wide-angle lenses are not
  supported. Thanks to local invariants the detector degrades gracefully
  under moderate distortion without explicit distortion modelling.
- **Grayscale input only.** Colour images must be converted upstream.
- **Single-image detection.** No temporal tracking.
- **Roughly-square cells.** Strongly anisotropic aspect ratios degrade
  detection — rescale the input first.

## Crates

| Crate | crates.io | Role |
|---|---|---|
| [`calib-targets`](crates/calib-targets) | [published](https://crates.io/crates/calib-targets) | Facade — the crate most users install. End-to-end `detect_*` / `detect_*_best`. |
| [`projective-grid`](crates/projective-grid) | [published](https://crates.io/crates/projective-grid) | Backbone — standalone grid graph, traversal, homography. |
| [`calib-targets-core`](crates/calib-targets-core) | [published](https://crates.io/crates/calib-targets-core) | Shared types: `Corner`, `LabeledCorner`, `TargetDetection`. |
| [`calib-targets-chessboard`](crates/calib-targets-chessboard) | [published](https://crates.io/crates/calib-targets-chessboard) | Invariant-first chessboard detector. |
| [`calib-targets-aruco`](crates/calib-targets-aruco) | [published](https://crates.io/crates/calib-targets-aruco) | ArUco / AprilTag dictionaries and decoding. |
| [`calib-targets-charuco`](crates/calib-targets-charuco) | [published](https://crates.io/crates/calib-targets-charuco) | ChArUco alignment and IDs. |
| [`calib-targets-puzzleboard`](crates/calib-targets-puzzleboard) | [published](https://crates.io/crates/calib-targets-puzzleboard) | Self-identifying PuzzleBoard, and the cylindrical PuzzlePole built on it. |
| [`calib-targets-marker`](crates/calib-targets-marker) | [published](https://crates.io/crates/calib-targets-marker) | Checkerboard + 3-circle marker boards. |
| [`calib-targets-print`](crates/calib-targets-print) | [published](https://crates.io/crates/calib-targets-print) | Printable target generation (JSON / SVG / PNG). |
| [`calib-targets-py`](crates/calib-targets-py) | PyPI | Python bindings (PyO3 / maturin). |
| [`@vitavision/calib-targets`](crates/calib-targets-wasm) | npm / repo-local | WebAssembly bindings. |
| [`calib-targets-ffi`](crates/calib-targets-ffi) | repo-local | C ABI bindings ([docs](./docs/ffi/README.md)). |

The printable-target CLI now ships with both the facade crate and the Python
package: `cargo install calib-targets` provides a `calib-targets` binary, and
`pip install calib-targets` provides the same command as a Python console
script. See [`crates/calib-targets/README.md`](crates/calib-targets/README.md)
for usage.

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps         # must produce zero warnings
mdbook build book
```

Pre-release quality gates (binding parity, typing stubs, WASM build, etc.)
are documented in [`docs/development/release-gates.md`](docs/development/release-gates.md).

## Diligence statement

This project is developed with AI coding assistants (Codex and Claude
Code) as implementation tools. The project author is an expert in
computer vision, validates algorithmic behaviour and numerical results,
and enforces quality gates before release.

## License

Dual-licensed under MIT or Apache-2.0, at your option. See [`LICENSE`](LICENSE)
and [`LICENSE-APACHE`](LICENSE-APACHE).
