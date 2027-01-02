# Changelog

All notable changes to this project will be documented in this file.

This project follows [Semantic Versioning](https://semver.org/).

Older releases are archived under [`docs/changelog/`](docs/changelog/);
see [Older releases](#older-releases) at the bottom for the index.

## Unreleased

## 0.20.0 — 2027-01-02

Moves to `chess-corners` 3.0. Detection results of the default configuration are
unchanged, bit for bit, except for a few re-detected ChArUco corners. The corner
config has four fields, and **a saved corner config has to be rewritten once, also if
it still loads**. See the [0.20.0 migration guide](docs/migrations/0.20.0.md). The C
ABI moves to 7.0.0.

### Changed

- **Breaking: the corner config is `threshold`, `scale`, `refiner` and
  `orientation`**, with the same names and values in Rust, Python, TypeScript, JSON
  and C. `scale` replaces `multiscale` and `upscale`, and `on_reject` of the refiner
  replaces `on_refiner_reject`. A config with a removed key fails with an error that
  says what to write.
- **Breaking: a key left out of a JSON, dict or JS corner config has its
  `default_chess_config()` value.** An omitted `refiner` was none and is now the
  saddle point: write `"refiner": null` for none. An omitted `threshold` was 30 in
  Rust and JavaScript and is now 15, as in Python.
- **Breaking: a refiner of your own drops the corners it rejects** unless it has
  `on_reject` `keep_center_of_mass`, as the default one does. Before, that
  was a setting of the detector, and the default kept them.
- **Breaking: an invalid corner config is an error.** It looked like an image without
  corners. In Rust `detect_corners` and `detect_chessboard_all` return a `Result`, and
  the board detectors refuse such a `params.chess` when they are constructed; Python
  raises a `ValueError` and JavaScript throws. A config without orientation is
  refused too, except by `detect_corners`: no board can be found with it.
- **JavaScript: a key that is `undefined` counts as omitted**, and `null` in place of a
  corner config means the default in every function. Some keys read `undefined` as
  `null`, the others threw.
- **Breaking: the npm package uses WebAssembly SIMD** and needs Chrome 91, Firefox 89,
  Safari 16.4, Node 16.4 or newer. In Node on an Apple M4 Pro a
  detection is 1.4 times (ChArUco) to 2.9 times (chessboard) as fast, with identical
  results.
- **ChArUco: a corner that is searched again near its markers needs two neighbouring
  pixels with a positive response**, as every other corner does; it was one. In rare
  images a detection gains or loses a corner; labels do not change.

### Added

- C: `ct_chess_config_init_default`, and `ct_chess_config_t.orientation`.

### Fixed

- **C on Linux and macOS: a program linked against the release archive no longer
  depends on where the library was.** The library had no name of its own, so the
  program looked for it at an absolute path: on macOS that of the build machine, where
  it never started, on Linux that of the archive when the program was linked.

### Removed

- **Breaking: the position covariance**: `position_covariance` of every corner type,
  the σ and variance factor fields of `DetectionQuality`, and the `quality` of a
  PuzzlePole, which had nothing else. To weight corners, use one constant.
- **Breaking: the Radon detector and every corner setting deprecated in 0.19.1.**

## 0.19.2 — 2027-01-02

ChArUco boards could get wrong corner ids. If you detect ChArUco boards, update. The
API is unchanged.

### Fixed

- **ChArUco: small board fragments no longer get wrong corner ids.** Until now the
  detector could return wrong ids without any sign of it. It accepted a placement
  that was only as good as the best chance match to expect among all those tried,
  so a fragment with one to three readable cells could land anywhere on the board,
  and plain black squares passed for markers. On rendered boards with
  squares of 8 to 28 px this happened in 0.9 % of the detections, and in 6 % of
  those with squares below 12 px. Images without the configured board could return
  ids too.

  A placement is now accepted only if a board with random codes would match the
  same cells as well with probability below one in a million. On the same images
  no id is wrong. The cost: 3 % of the images that decoded correctly before return
  nothing now, mostly those with squares below 20 px, and a fragment that shows a
  single 4×4 marker never gets ids. There is no setting for this.

  Another board of the same dictionary can still be labelled if the visible part
  also occurs on the configured one: use different dictionaries or id ranges for
  boards that share a scene.

  In the diagnostics, `evidence_at_chance` keeps its fields; `chance_level` is now
  the evidence that this test asks for.

### Changed

- **ChArUco: each marker bit is read over its own printed area** instead of 3×3
  pixels, so boards with small squares decode more often: on the same images 26 %
  more detections and 24 % more corners. `sample_cell` of `calib-targets-aruco`
  reads this way too; the ArUco scan functions are unchanged.

## 0.19.1 — 2027-01-01

Moves to `chess-corners` 2.4. Detection results of the default configuration are
unchanged, bit for bit. Every setting still works, but those that `chess-corners`
3.0 removes are now deprecated. The C ABI stays at 6.0.5.

### Changed

- With the opt-in `DiskFit` orientation detections change, because it now runs on
  every corner and its axes differ. Corners are gained and lost, mostly on
  PuzzleBoards, and a difficult image can change between found and not found.

### Deprecated

- **Corner settings that become constants in `chess-corners` 3.0.** Remove them from
  your config; the value in brackets is the one that stays: `nms_radius` (2),
  `min_cluster_size` (2), `merge_radius` (3), the pyramid's `levels` (2), `min_size`
  (128) and `refinement_radius` (3), the saddle point's `max_offset` (1.5),
  `det_margin` (0.001) and `min_abs_det` (0.0001), `center_of_mass.radius` (2), and
  `ring` (`canonical`; `use_radius10` in C).
- **The Radon detector and the position covariance** (`uncertainty`, `noise_sigma`),
  which `chess-corners` 3.0 removes. To weight corners, use one constant for all of
  them: on real images the covariance does not tell accurate corners from inaccurate
  ones.
- Rust warns where you use a deprecated name. Python raises a `DeprecationWarning`
  when you set another value than the one that stays, or switch the covariance on;
  `MultiscaleConfig.pyramid()` has 3 levels, so write `pyramid(levels=2)`.
  TypeScript, the JSON Schemas and the C header carry the mark.

## 0.19.0 — 2026-12-31

The saddle-point refiner now places the corners of every target by default.
Positions move by a fraction of a pixel: clearly more accurate on sharp images,
slightly less on strongly blurred ChArUco boards. One setting brings the previous
placement back; see the [0.19.0 migration guide](docs/migrations/0.19.0.md). A
minor release because results change; no API change. C API results are unchanged,
and the C ABI stays at 6.0.5.

### Changed

- **Corners are placed by the saddle-point refiner by default, for every
  target.** `default_chess_config()` and the defaults of the Python and WASM
  bindings now fit the 5 × 5 image patch around each corner; a corner the fit
  rejects keeps its center-of-mass position, the previous default. On the
  synthetic accuracy suite the RMS corner error (median over its 80 conditions
  per target) falls from 0.079 to 0.020 px on chessboards, 0.138 to 0.028 px on
  ChArUco, 0.279 to 0.057 px on PuzzleBoards and 0.075 to 0.018 px on marker
  boards, with no wrong label before or after. On
  real images it is clearly lower on sharp images and slightly higher on strongly
  blurred ChArUco boards. Detection takes about as long as before; a detection can
  gain or lose a few corners at the blurred edge of a board.
  To go back: `default_chess_config().without_refiner()` in Rust,
  `ChessConfig(refiner=None)` in Python, `refiner: null` in JavaScript.
  A partial JSON, dict or JS corner config is unchanged: an omitted `refiner`
  still means none. The C API has no default corner config, so C callers choose
  `CT_REFINER_KIND_SADDLE_POINT` themselves; the examples now do.

## 0.18.2 — 2026-12-25

Moves to `chess-corners` 2.2, whose corner detection is several times faster in
builds without the nightly `simd` feature, the Python wheels included. No
breaking change, and detection results of the default configuration are
unchanged. The C ABI moves to 6.0.5 (no type, layout or symbol change; results
change only with the opt-in corner stages listed below).

### Fixed

- **A corner config that leaves out `refiner` runs without one again.**
  `chess-corners` 2.2 fills the keys missing from a JSON, dict or JS corner
  config from its new default, which adds a saddle-point refiner that drops the
  corners it rejects. Releases since 0.16.0 accept `chess-corners` 2.2, so a Rust
  application that resolves it got that refiner from a config such as
  `{"threshold": 15.0}`. In the `chess` field of the ChArUco, PuzzleBoard,
  PuzzlePole and marker-board params, and in the corner config argument of the
  Python and WASM functions, a missing key now has its `DetectorConfig::chess()`
  value whatever the `chess-corners` default is. A `DetectorConfig` you
  deserialize yourself still follows `chess-corners`.
- ChArUco detection from corners you supply no longer panics with
  `chess-corners` 2.2 when `params.chess` holds a localizer it rejects, such as
  a saddle-point radius of 0.

### Changed

- **Requires `chess-corners` 2.2.** The opt-in stages of the corner config
  change results; see its
  [release notes](https://github.com/VitalyVorobyev/chess-corners-rs/blob/main/docs/changelog/2.2.0.md):
  - the pyramid (`multiscale`) finds more corners, mainly on small squares;
  - `upscale` merges duplicates by `merge_radius` in input pixels, and the
    saddle-point refiner then fits the input image, so its corners are more
    accurate and carry a position covariance;
  - with the saddle-point refiner, a corner whose fit does not converge has its
    center-of-mass position.
- `chess-corners` 2.2 rejects a corner config with a negative or non-finite
  `threshold` or `merge_radius`, or a saddle-point radius outside `1..=255`.
  Some of these returned corners before; `detect_corners` now returns none, as
  for any rejected config. `DetectorConfig::validate` says what is wrong.

## 0.18.1

The WASM board presets take the caller's cell size. No breaking change, and
detection results are unchanged; the C ABI stays at 6.0.4. The workspace
requires `projective-grid` 0.15.1.

### Added

- **WASM: optional `cell_size`** as the last argument of `charuco_sweep_for_board`,
  `puzzleboard_sweep_for_board`, `default_charuco_params` and `default_puzzleboard_params`.
  They always used 1, so a sweep reported every corner's `target_position` in squares rather
  than in the caller's units. Omitting it still means 1.

### Changed

- The public browser demo is the
  [calib-targets lab on vitavision.dev](https://vitavision.dev/labs/calib-targets/).
  The published `demo/` page redirects to it, and the book links to it instead
  of embedding the demo. `demo/` remains as a development and test app.

## 0.18.0

More chessboard corners on dense, distorted boards with no new wrong labels,
geometric checks that keep wrong ChArUco fragments and mirrored grids out,
and an opt-in blur-aware photometric corner refiner with a physical defocus
model. A minor release: the facade now borrows images as `GrayImageView`, and
the `detect_*_best` sweeps share one contract; see the
[0.18.0 migration guide](docs/migrations/0.18.0.md). The C ABI moves to 6.0.4
(no type, layout or symbol change; detection results change as described
below), and the workspace requires `projective-grid` 0.15.0.

The photometric refinement, defocus and patch-residual APIs are new and may
still change in a minor release; they are not yet in the C ABI, and only
partly in the Python and WASM bindings.

### Breaking

- **The facade borrows images.** Every `calib_targets::detect::*` and
  `calib_targets::blur::*` function that took `&image::GrayImage` now takes
  `&GrayImageView<'_>`; wrap an `image::GrayImage` with
  `detect::gray_view(&img)` (zero-copy). `detect::gray_image_from_slice` is
  replaced by `detect::gray_view_from_slice` (zero-copy), which also rejects a
  zero width or height as `InvalidGrayDimensions`. `detect` and `blur` no
  longer need the `image` feature, and that feature no longer pulls in
  `chess-corners`.
- **One rule for every `detect_*_best` sweep.** An empty config list returns
  the new `DetectError::EmptySweep`; an invalid config (or any other misuse
  error) stops the sweep and is returned instead of being skipped; on a tie
  the first config's result wins (chessboard and marker-board sweeps used to
  keep the last). In Python and WASM, `detect_*_best` with an empty or invalid
  config list now raises / throws instead of returning `None` / `null`.
- `calib_targets_core::axis_estimate_to_next` is removed; use
  `LocalAxis::from(axis)`.
- `calib-targets` drops its optional `tracing-log` / `tracing-subscriber`
  dependencies (the `tracing` feature behaves the same). The PuzzleBoard
  code-map tools need `--features tools`, and the FFI
  `package-release-archive` binary needs `--features package-archive`.
- `PuzzlePoleDetector::new` refuses a decode window below the measured
  uniqueness floor (5 × 8 corners) with the new
  `PuzzlePoleDetectError::WindowBelowFloor`; the PuzzlePole parameter schema
  minima match.
- Requires `projective-grid` 0.15 (its `D4_TRANSFORMS` table is reordered and
  `GRID_TRANSFORMS_D4` removed; see its changelog).
- `MarkerBoardDetector::new` returns `MarkerBoardParamsError` (was
  `ChessboardParamsError`) and validates the board layout and circle
  parameters; the facade reports these as the new
  `DetectError::MarkerBoardParams` instead of `DetectError::ChessboardParams`.
- ChArUco `MarkerDetection::score` is now the geometric-mean bit likelihood
  `exp(mean log-likelihood)` in `(0, 1]`; it was `sigmoid(mean log-likelihood)`,
  which never exceeded 0.5.

### Added

- **Blur-aware photometric corner refinement.**
  `calib_targets_core::blur::fit_corner_photometric` jointly fits each
  corner's sub-pixel position (with a correlation-robust covariance), the
  local axes, an anisotropic blur covariance `Σ`, the radiometric response
  (linear, sRGB or free gamma) and optionally print ink bleed, eliminating
  contrast and black level by variable projection. A blur field fitted over
  the board feeds a first-order correction of the corner bias a spatially
  varying blur causes. The facade adds `*_photometric` and
  `refine_*_corners` for chessboard, ChArUco, PuzzleBoard and marker boards
  (`schemas/board_photometric_options.json`), with `refine_*` in Python and
  WASM. `DisplaySurfaceModel` (e.g. `pocketbook_eink`) models e-ink display
  targets: pixel pitch, display MTF and gray quantization. `charuco_blur`
  joins the per-corner blur functions. Opt-in: detection results are
  unchanged unless you call these.
- **Physical defocus and a photometric bundle-adjustment interface.**
  `calib_targets_core::blur::ThinLensDefocusModel` predicts the blur
  covariance and signed circle of confusion from depth, focal length,
  aperture, focus distance and Scheimpflug sensor tilt, with analytic
  derivatives. `PatchResidual` extracts a corner's in-support pixels and
  evaluates residuals with exact Jacobians in the homography, image
  displacement, blur covariance, gamma and ink bleed, eliminating contrast and
  black level by Golub–Pereyra variable projection, so an outer solver can
  refine pose, focus and tilt from pixels. The facade's `*_patches` functions
  extract the patches of a detection. The bench accuracy suite renders
  rotated anisotropic Gaussian, Moffat and Airy kernels, tilted-sensor
  defocus, exposure and e-ink surfaces.
- **PuzzlePole parity:** `diagnose_puzzlepole{,_with_corners}` in Rust,
  Python and WASM, the WASM PuzzlePole detect / params functions,
  `schemas/puzzlepole_params.json`, and the TypeScript declarations.
- Conversions between printable target specs and detector board specs
  (`PuzzleBoardTargetSpec::{from_board_spec_mm, to_board_spec}`,
  `PuzzlePoleTargetSpec::{from_pole_spec_mm, to_pole_spec}`,
  `MarkerBoardTargetSpec::to_board_spec`), `CellCoords::new`,
  `CellOffset::new`, and `CellCoords` ↔ `Coord` conversions.

### Changed

- Detector crates no longer build diagnostics they do not return when the
  `diagnostics` feature is off; every production source file is under 1,000
  lines (large modules split, no behaviour change); the CLI's target-geometry
  flags are shared between `init`, `gen` and `gen-screen` (names and defaults
  unchanged).

- **PuzzleBoard / PuzzlePole edge-dot sampling** reads each dot with a
  matched filter of sample pairs placed symmetrically across the edge in the
  two adjacent cells, corrected for the grid line's lens curvature, against
  bright/dark references taken from each cell's dot-free interior; it used to
  keep the most confident of a few disk samples. This can change which bits
  decode, and therefore which frames decode. `sample_radius_rel` now scales
  that filter and is clamped to `[0.02, 0.22]`.
- `chessboard_blur`, `puzzleboard_blur` and `marker_board_blur` use the
  variable-projection solver by default; their numbers move slightly.

### Fixed

- Python `gray_image_from_py` reads non-C-contiguous (e.g. Fortran-order)
  arrays in logical order; they could come out scrambled before.
- **Grid orientation is always right-handed.** Canonicalizing a labelled grid
  to image axes picked the transpose from a single coordinate comparison, so a
  strongly sheared view could come out mirrored (a reflection that
  rotation-only decoders cannot undo) or with `+i` pointing down. It now picks,
  among the four handedness-preserving transforms, the one whose axes best
  align with image `+x` / `+y`.
- **ChArUco fragment merge checks every fragment geometrically.** Fragments
  were grouped by alignment rotation alone and merged without a position
  check; they are now merged only when their corners agree with the merged
  board's homography within half the local cell pitch, so a fragment decoded
  one cell off can never join, and a fragment that cannot be checked is left
  out.
- **Chessboard recall is higher with no new wrong labels.** Grid growth,
  hole filling, local-homography validation and component merge were fixed
  (merge direction, deterministic tie-breaks, unit step vectors, collinear
  local bases, diagonal-only hole candidates, an `f64` DLT), and a
  scale-free local-shape check now removes gross kinks and their dangling
  frontier leaves on components of any size. Dense, strongly distorted
  boards gain many corners; a few blurred frontier corners are dropped.
- Correctness and determinism fixes across the detectors: mesh-warp bounds and
  quad winding, Otsu `<=` polarity in ArUco and ChArUco, edge-clamped ArUco
  sampling, deterministic marker dedup, PuzzleBoard component-conflict checks
  in pixel space, PuzzlePole spec validation, marker-board probe bounds, and
  non-finite / empty-image guards in the bilinear samplers.

## 0.17.0

Per-corner blur measurement, and two fixes that stop wrong labels on boards
blurred past readability. A minor release: rarely used public surface is
removed; see the [0.17.0 migration guide](docs/migrations/0.17.0.md). The C ABI
moves to 6.0.3 (no type or layout change), the Python and WASM APIs are
unchanged, and the workspace requires `projective-grid` 0.14.6.

### Breaking

Rarely used public surface with no in-workspace consumers is removed.

- `calib_targets_core::RectifiedView` and `RectToImgMapper` removed. For a
  rectified view of a detected board use `calib_targets_chessboard`'s
  `rectify_from_chessboard_result` or `rectify_mesh_from_grid`.
- `calib_targets_core::square_predict_grid_position` removed; call
  `projective_grid::expert::lattice::predict_grid_position(grid, idx,
  LatticeKind::Square)` and read the prediction's `position`.
- The `dataset` feature of `calib-targets-chessboard` is removed; beyond an
  unused dependency it only enabled `diagnostics`, which you can enable
  directly.

### Added

- **Per-corner blur.** `calib_targets::blur::{chessboard_blur,
  puzzleboard_blur, marker_board_blur}` measure, at every labelled corner of a
  detection, the blur kernel's 2 × 2 covariance `Σ` (lens and pixel aperture
  together, px²), `σ = √(tr Σ / 2)` and their standard errors, from the
  original image and the board's known print, or say why not
  (`BlurDecline`). The fit models the exact Gaussian-blurred print under a
  free local homography and illumination; its standard errors stay honest on
  correlated real-image residuals. On synthetic renders `σ` is unbiased to
  0.1 % with honest standard errors, and an anisotropic kernel is recovered
  with its orientation. The validated range ends at a blur of 0.3 of the
  local cell: a corner whose fitted `σ` exceeds it is declined
  (`TooBlurred`). Separate from detection: corner types, detection
  results and the C ABI are unchanged; ChArUco and the bindings are not
  covered yet. See the book's *Corner blur* page. The estimator itself is
  `calib_targets_core::blur::estimate_corner_blur`.
- `ChessboardDetection::to_target_detection` and
  `ChessboardDetection::corner_map`: the detection as the shared
  `TargetDetection` carrier and as a grid → position `CornerMap`.

### Fixed

- **ChArUco no longer places the board on a chance marker read.** The
  board-level matcher kept the best of every board placement it scored and
  accepted it whenever its cells favoured it over random bits. A maximum over
  hundreds of placements routinely does: under blur that smears the markers
  below resolution, a small grid fragment of marker-interior corners with one
  cell read as a marker with a few bits wrong was accepted, and its corners
  shipped with wrong ids. The chosen placement must now carry more evidence
  than the best of the placements searched reaches by chance (`ln` of their
  number); such frames decline instead. Diagnostics report it as the
  `evidence_at_chance` rejection (`RejectReason::EvidenceAtChance`, also in
  the WASM typings). No detection on the synthetic accuracy grid
  or the regression images changes except the one that was wrong.
- **The chessboard's final wrong-label check now runs on small detections.**
  It was armed only once a detection had 40 labelled corners, so a small
  "grid" assembled from non-board saddles (edges several times longer than
  their neighbours on the same grid line) could be delivered unexamined; one
  was, by `detect_chessboard` on a ChArUco board blurred past readability.
  The check already judges an edge only where it has enough nearby edges to
  compare with, so it now applies to every component. This covers every
  detector built on the chessboard grid; no detection on the synthetic
  accuracy grid or the regression images changes.

### Changed

- `calib_targets_core::GRID_TRANSFORMS_D4` is now `projective-grid`'s
  alignment-order D4 table, re-exported; its values and order are unchanged.
- `calib-targets-puzzleboard` no longer depends on `chess-corners` outside its
  tests.
- The Python examples `overlay_chessboard.py`, `overlay_chessboard_grid.py` and
  `overlay_puzzleboard_dataset.py` are removed: they read JSON that no
  detector produces any more.

## 0.16.3

A grid-labelling fix and a leaner build. Upgrade from 0.16.2; no API change.
The C ABI moves to 6.0.2 (no type or layout change), and the workspace requires
`projective-grid` 0.14.5.

### Fixed

- **A missing corner no longer costs a whole patch of the board.** The square
  grid walk discarded an entire connected component at the first corner-label
  conflict, and a grid cell that spans a missing or undetected corner produces
  one: walking into it labels the far corners one cell off. A shared edge is
  now walked only when the neighbouring cell continues the current one to
  within half a cell, so a hole costs only its own cells. Dense, partly
  occluded boards keep corners that were dropped before, with no wrong labels;
  occasionally a corner next to a hole is now dropped by a later recovery
  stage instead. This applies to every target built on the chessboard grid.
- **Supply chain.** `zip` moves to 9.0.5 (RUSTSEC-2026-0548). The advisory
  concerns stream extraction, which the FFI packaging code does not use.

### Changed

- The build no longer compiles C or assembly for spatial queries:
  `projective-grid` drops `kiddo` (and with it `generator`, whose build script
  ran `cc`) for its own small kd-tree, which keeps detection speed on par.
  Builds without the `tracing` feature no longer compile `tracing-subscriber`.
  Labels and detection speed are unchanged by the switch.
- `projective-grid` 0.14.5 also makes its lattice fit exact on exact data
  and stops a missing point from dropping a whole hex board; see its
  [changelog](crates/projective-grid/CHANGELOG.md).

## 0.16.2

### Added

- Generate Chessboard, ChArUco, and PuzzleBoard targets for grayscale displays
  with the Rust and Python `calib-targets gen-screen` command, the
  `render_screen_target` API, or **Generate → Screen** in the web playground.
- Export a native-resolution PNG with whole-pixel checker squares and centered
  ChArUco marker cells. PuzzleBoard keeps the requested dot ratio and samples
  curved edges in grayscale.
- Record the closest fitting physical square size, board placement, and
  realized target geometry in the calibration JSON. Follow the
  [screen-target tutorial](https://vitalyvorobyev.github.io/calib-targets-rs/book/tutorial_screen_target.html)
  to display the PNG at 1:1 and detect with the saved geometry.

## 0.16.1

A ChArUco fix: a frame could be labelled with the whole board shifted by one or
more squares, every corner with a wrong id. Upgrade from 0.16.0; no API change.
The C ABI moves to 6.0.1 (no type or layout change), and the workspace requires
`projective-grid` 0.14.4.

### Fixed

- **ChArUco no longer labels a board shifted by whole squares.** The board
  matcher scored each candidate placement of the board by summing the soft-bit
  log-likelihoods of the cells that placement expects a marker in. A ChArUco
  board carries a marker in only half of its squares, so placements shifted by
  an odd number of squares were scored on disjoint cells and their sums were
  not comparable: the placement whose expected marker cells read least
  informatively paid the smallest penalty. In dark, low-contrast frames, where
  plain squares read as uniform and carry almost no weight, a placement laying
  plain squares over the observed markers could win and pass the margin gate.
  On a real frame it shifted every id by (+1, +2) squares, while OpenCV's
  detector agreed with none of them. Placements are now scored by the
  log-likelihood ratio of their expected markers against random bits, so every
  placement is judged on the same cells; the acceptance margin is the gap to
  the runner-up as a share of the evidence the best placement's cells could
  carry, and a placement with no positive evidence is never accepted. Frames
  that were rejected because their placements tied are now detected.
- **Reported markers are what the image shows.** A ChArUco marker is reported
  only where its own cell supports it, and its `code` and `hamming` are the
  bits read from that cell. They were the expected code and `0`, so a wrong
  placement looked like a clean decode.

### Changed

- Requires `projective-grid` 0.14.4, which re-exports the `nalgebra` its API is
  written in (`projective_grid::nalgebra`).

## 0.16.0

Moves to `chess-corners` 2 (2.1), can report each corner's position covariance on
every detection result (opt-in), and summarises every detection's localization
quality. A breaking release: the `ml-refiner` feature and the Förstner refiner
are gone, the corner config's refiner and uncertainty settings take
`chess-corners` 2.0's shape, and `AxisEstimate::sigma` is renamed
`fit_std_error`. Corner positions, labels and ids are unchanged, except where
noted below (the grid builder's clutter fix, the marker board and ChArUco
re-detection). The C ABI moves to 6.0.0, and `projective-grid` to 0.14.3 (the
clutter fix). See [`docs/migrations/0.16.0.md`](docs/migrations/0.16.0.md).

### Added

- **`uncertainty` and `refiner` on the ChESS config** (`DetectorConfig`
  upstream), on every binding: `Uncertainty::{Off, Propagated { noise }}` with
  `NoiseLevel::{Estimate, Known(σ)}` selects whether, and with which image
  noise level, each corner's position covariance is computed (off by
  default), and `refiner: Option<ImageRefiner>` selects the saddle-point image
  refiner. Rust: `Uncertainty`, `NoiseLevel` and `ImageRefiner` are
  re-exported from `calib_targets::detect` and `calib_targets_core`. Python:
  `Uncertainty.off()` / `Uncertainty.propagated(noise_sigma=None)` and
  `ImageRefiner.saddle_point(...)`. WASM typings: `Uncertainty`, `NoiseLevel`,
  `ImageRefiner`. C ABI: `ct_chess_config_t::uncertainty`
  (`CT_UNCERTAINTY_OFF = 0`, `CT_UNCERTAINTY_PROPAGATED`) and `noise_sigma`
  (the known level, read only when propagated). JSON Schemas updated.
- **Per-corner position covariance on every result.** `ChessCorner`,
  `ChessboardCorner`, `LabeledCorner`, `CharucoCorner`, `PuzzleBoardCorner`,
  `PuzzlePoleCorner` and `MarkerBoardCorner` gain
  `position_covariance: Option<PositionCovariance>` — `{ xx, xy, yy }` in px²,
  image frame, as `chess-corners` measured it (noise propagated through the
  localizer plus its systematic error). New `calib_targets_core::PositionCovariance`
  with `sigma_max_px`, `mahalanobis_sq` and `transformed` (`G Σ Gᵀ`). It is
  `None` under `uncertainty: Off` (the default), with an `upscale` stage, when
  the frame's noise estimate declines (typical of JPEG input — supply a known
  noise level), and when a saddle-point refinement does not converge. A
  ChArUco corner re-detected near its marker-predicted position carries the
  covariance of that re-detection. Serialized as `null` when absent; JSON
  without the key (e.g. a corner cloud for `*_with_corners`) still reads.
  Python: `PositionCovariance` and a `position_covariance` field (default
  `None`) on every corner dataclass. WASM typings: `PositionCovariance` and the
  field on every corner shape. C ABI: `ct_position_covariance_t`, and
  `ct_labeled_corner_t` / `ct_chessboard_corner_t` append
  `has_position_covariance` + `position_covariance`.
- **`on_refiner_reject` on the ChESS strategy** (`OnRefinerReject`, from
  `chess-corners` 2.1), on every binding. It says what happens to a corner the
  saddle-point refiner rejects. `default_chess_config()` sets
  `KeepCenterOfMass`, so a user who opts into the refiner keeps those corners
  at their center-of-mass position instead of losing them. Default output is
  unchanged: the setting has no effect without a refiner. Rust:
  `OnRefinerReject`, re-exported from `calib_targets::detect` and
  `calib_targets_core`. Python: `OnRefinerReject` and
  `ChessStrategyConfig.on_refiner_reject`. WASM typings: `OnRefinerReject`.
  C ABI: the saddle-point refiner kind keeps the center of mass. JSON Schemas
  updated.
- WASM typings declare the Radon strategy (`RadonConfig`, `PeakFitMode`) and
  `PuzzleBoardAdvancedTuning.edge_consensus`.
- **Per-detection localization quality.** `ChessboardDetection`,
  `CharucoDetection`, `PuzzleBoardDetection`, `PuzzlePoleDetection` and
  `MarkerBoardDetection` gain `quality: DetectionQuality`
  (`calib_targets_core::DetectionQuality`, re-exported by every detector crate
  and the facade): the frame's `noise_sigma`, `covariance_coverage`,
  `median_sigma_px` / `p95_sigma_px`, and a leave-one-out local check —
  each corner with at least six of its eight grid neighbours is predicted from
  them alone (the intersection of the lines through its opposite neighbours),
  giving `local_residual_rms_px` and a robust variance factor
  `variance_factor` (σ̂₀², the residuals whitened by the corner's and the
  prediction's covariance) with their corner counts. Report-only: nothing gates
  on it. `noise_sigma` is set when the corners carry a covariance and the
  detector ran the corner pass itself (every image-level `detect`, `diagnose`
  and `*_best` entry point), `None` for `*_with_corners`; the local residual is
  measured either way. A PuzzlePole reports the covariance statistics only (the
  local check presumes a planar target). Serialized under `quality`; JSON
  without it still reads. `DetectionQuality::from_corners` /
  `from_covariances` measure any corner set. Measuring costs a few µs per frame.
  Python: `DetectionQuality` dataclass and a `quality` field on every detection
  dataclass. WASM typings: `DetectionQuality` and the field on every detection.
  C ABI: `ct_detection_quality_t`, appended as `quality` to
  `ct_chessboard_result_t`, `ct_charuco_result_t`, `ct_marker_board_result_t`
  and `ct_puzzleboard_result_t`. Book: new page "Corner uncertainty & detection
  quality".
- **Ground-truth accuracy suite** (`bench accuracy [--quick]`, not published):
  renders every family's printed board with exactly known corners
  (16 × 16 supersampling, lens blur, noise, 8-bit quantisation) over cell size,
  rotation, tilt, blur, noise and distortion, and scores recall, wrong labels,
  RMS error, bias and the covariances' variance factor against the truth. A
  quick subset runs in `cargo test` as a regression gate. Summary on the book's
  uncertainty page.

### Changed

- **Requires `chess-corners` 2.1.** It is semver-compatible with 2.0 and has
  the same MSRV.
- **The localizer default is decided on real images, and stays the center of
  mass.** On real calibration images, measured as paired held-out
  reprojection and homography residuals, the saddle-point refiner helps on
  sharp chessboards. It does not help on strongly blurred corners or on
  small-cell ChArUco boards. It stays an opt-in, and the book's uncertainty
  page says when to enable it. The same study found that thresholding corners
  by their reported covariance does not improve a calibration, so the
  covariance stays a report and no threshold is recommended.

- **`chess-corners` 2.0.** The position covariance is off by default
  (`Uncertainty::Off`): weighting a real calibration by it has not been shown
  to help, its real-data floor was fitted on one camera, and it costs a
  per-image noise estimate plus a few percent of the corner pass. Opt in with
  `Uncertainty::Propagated`. When it is on, ChArUco reuses the frame's noise
  level for the corners it re-detects (the `*_best` ChArUco sweep shares it
  across configs). Corner sets and positions are unchanged by the tier.
- **The refiner moved out of the ChESS strategy.** `chess-corners` 2.0 makes
  image refinement one optional stage: `DetectorConfig::refiner:
  Option<ImageRefiner>` (`None`, the default, keeps the ChESS center of mass),
  and the center-of-mass tuning is `ChessConfig::center_of_mass`. JSON:
  `strategy.chess.refiner` becomes a top-level `"refiner"` (`null` or
  `{"saddle_point": {...}}`); `uncertainty` becomes `"off"` or
  `{"propagated": {"noise": "estimate" | {"known": σ}}}`, and the top-level
  `noise_sigma` is gone. Config loaders reject unknown keys, so a stale 1.x key
  fails to load instead of being dropped (Python `ChessConfig.from_dict` too).
- **`AxisEstimate::sigma` is `fit_std_error`**, following `chess-corners` 2.0:
  the least-squares standard error of the axis fit in radians, a fit-quality
  score rather than a calibrated 1σ. Values are about 15% smaller than 1.x
  `sigma` at the median, and 1.7.1 fixed RingFit scores that were reported on
  the wrong axis. The admission gate that compares it with the 15° alignment
  tolerance is unchanged, so it now admits slightly more corners; with the
  grid builder's clutter fix (below) labels are unchanged on the public
  regression set, and elsewhere a few frontier corners a recovery booster used
  to add are no longer added. JSON key `axes[].fit_std_error` (WASM typings,
  Python corner dicts, diagnostics traces).
- The Python `detect_chessboard` / `detect_chessboard_all`, the WASM
  `detect_chessboard*`, `detect_marker_board` and `diagnose_*`, and the C
  chessboard detector now run the corner pass through the same front end as
  the facade, so their results know the frame's noise level. Output is
  otherwise unchanged.
- **C ABI 6.0.0**: `ct_chess_config_t` appends `noise_sigma`
  (`ct_optional_f32_t`) and `uncertainty` (`ct_uncertainty_t`;
  `CT_UNCERTAINTY_OFF = 0`, so zero-initialised means no covariance);
  `ct_refiner_config_t` drops the Förstner tuning. `ct_labeled_corner_t` and
  `ct_chessboard_corner_t` append
  `has_position_covariance` and `position_covariance`, so caller-allocated
  corner arrays must be rebuilt against the new header. The four result headers
  append `quality` (`ct_detection_quality_t`).
- **One "board not found" convention on every surface.** New
  `DetectError::is_not_found()` (and `is_not_found` on
  `CharucoDetectError`, `PuzzleBoardDetectError`, `PuzzlePoleDetectError`,
  `MarkerBoardDetectError`) separates a miss from a misuse. Python: every
  `detect_*` function returns `None` for a miss — ChArUco, PuzzleBoard and
  PuzzlePole (and their `_with_corners` / `_best` forms) used to raise
  `RuntimeError` — and raises `ValueError` for a misuse; `detect_chessboard`
  and the chessboard / marker-board sweeps no longer turn an invalid config
  into `None`. WASM: `null` for a miss, a thrown error for a misuse (ChArUco
  and PuzzleBoard used to throw on a miss). C: a detection error that is not a
  miss is `CT_STATUS_CONFIG_ERROR` rather than `CT_STATUS_NOT_FOUND`.
- **ChArUco takes its marker sampling geometry from the board.**
  `CharucoParams.scan` (a `ScanDecodeConfig`) is replaced by `inset_frac`
  (default `0.06`), the one sampling knob the detector reads; the marker's
  size and border ring come from `board.marker_size_rel` and
  `board.border_bits`. Previously a config that named the board but not
  `scan` — the ordinary shape of a stored or Python config — sampled the
  marker as filling its whole square; its `min_border_score`, `dedup_by_id`
  and `multi_threshold` were never read. A stale `scan` key now fails to
  load. C: `ct_charuco_detector_params_t::inset_frac` replaces `scan`, and
  `ct_charuco_board_spec_t` gains `border_bits`.
- ChArUco `detect_with_corners` reads the uncertainty settings of
  `params.chess` for the corners it re-detects, and unless they supply a known
  noise level estimates the frame's noise once per call when it re-detects
  one; `detect` reuses its own corner pass's level.

### Removed

- **The `ml-refiner` feature** of every crate and the Python package:
  `chess-corners` 2.0 removed the ML refiner (dominated by the saddle-point
  refiner). Use `ImageRefiner::SaddlePoint`.
- **The Förstner refiner** everywhere (Python `ForstnerConfig`, WASM
  `ForstnerConfig`, C `CT_REFINER_KIND_FORSTNER` and `ct_forstner_config_t`),
  removed by `chess-corners` 2.0. Use the saddle-point refiner.
- Python `ChessRefiner` and the deprecated `RefinerConfig` shim (use
  `ImageRefiner` and `ChessStrategyConfig.center_of_mass`), and
  `ChessConfig.noise_sigma` (use `Uncertainty.propagated(noise_sigma=σ)`).
  WASM typings: `ChessRefiner`, `RefinerConfig`, `RadonRefiner`,
  `ChessConfig.noise_sigma`.
- **Config knobs nothing read.** `PuzzleBoardParams.px_per_square` (never
  read by the PuzzleBoard detector); `aruco::ArucoScanConfig`; Python
  `ChessboardParams.chess` (a Python-only carrier the detectors never saw),
  `OrientationClusteringParams`, `GridGraphParams` and the debug result
  classes `OrientationHistogram`, `GridGraphNode`, `GridGraphNeighbor`,
  `GridGraphDebug`, `ChessboardDebug` (no Rust counterpart, returned by
  nothing); Python and WASM `ScanDecodeConfig` mirrors; C
  `ct_scan_decode_config_t` and `ct_puzzleboard_params_t::px_per_square`.
- `FrameNoise` (`#[doc(hidden)]`, workspace-internal): the corner front end
  reads the frame's noise level from `chess-corners`
  (`Detector::last_noise_sigma`) instead of estimating it itself;
  `CornerFrame` carries `noise_sigma`.
- **Marker-board circle candidates are judged against an empty square.** A
  `CircleCandidate`'s `contrast` is now how far its disk-minus-ring reading
  (`score`, unchanged) departs from what a disk-free square of the same colour
  reads in the same image, and its `polarity` is the sign of that departure.
  Candidates are ranked by that contrast and must reach half the black-to-white
  range the scorer sees on the grid; `CircleScoreParams::min_contrast` is an
  absolute floor under that bar. On a sharp board the values barely move.
  Candidates need a grid with at least seven squares of each colour.

### Fixed

- **Clutter inside a board's cells could split the grid or cost cells.** A
  feature inside a cell — print texture, a dot, an occluder's edge — joins the
  Delaunay triangulation and turns that cell's triangle pair into a fan, so the
  cell never forms a quad; along a narrow strip of cells this disconnected a
  board into pieces. The grid builder now drops, before the cell test, every
  feature none of whose Delaunay edges is a grid edge — it belongs to no cell —
  and triangulates once more. Removing such a vertex keeps every other
  triangle, so no cell is lost. On `testdata/puzzleboard_reference/example5.png`
  the chessboard detector labels 2514 corners in one component instead of
  2270, and the regression sets gain recall throughout; a few corners at board
  frontiers that a recovery booster used to add are no longer added, and wrong
  labels the previous builder delivered at a board's edge on some frames are
  gone. Grid building is also faster on cluttered frames (fewer fragments
  downstream).

- **Marker boards were labelled in the wrong frame when their circles were not
  resolved** (synthetic boards with 8 px squares and a 1.5 px blur, disks 4 px
  across): under blur every empty square reads a disk-to-ring difference of its
  own colour — the ring picks up the neighbouring squares — so circle-free
  squares became candidates, the frame search found a coincidental match among
  them, and every identified corner was off by whole squares. Judged against
  what a disk-free square of the same colour reads, empty squares stay within
  5 % of the black-to-white range and resolved disks read 58–97 %, so the
  detector now declines these boards. It also identifies two blurred 16 px
  conditions it used to refuse as ambiguous. The accuracy suite has no wrong
  labels in any family.
- **Marker-board corners off the board were delivered**, labelled outside the
  board's `rows` × `cols` extent — negative on the low side — and without an
  id. On the public marker-board sample, a T-junction where the outer squares
  meet the margin came back as `(8, -1)`. Only the board's inner corners are
  delivered now, each with its id.
- `MarkerBoardDiagnostics::inliers` now runs parallel to the delivered corners;
  it was in the chessboard stage's order while the corners were sorted.
- **ChArUco re-detection ignored the configured localizer and could ship a
  corner on the wrong feature.** ChArUco re-detects a corner in a small window
  in two stages, grid smoothness and corner validation. That re-detection
  always used the saddle-point refiner, whatever `chess.refiner` said, so a
  default (center-of-mass) detection mixed two localizers.
  - **The wrong-feature defect.** Corner validation flags a corner because it
    disagrees with the board. The corner it re-detected in its place was
    accepted wherever the strongest response in the window lay, up to half a
    cell from the board-predicted position. On blurred, obliquely viewed boards
    that was sometimes a marker-bit saddle or a neighbouring edge, several
    pixels off.
  - **The fix.** Re-detection now localizes exactly like the front end: the
    same ChESS ring, the same center-of-mass settings and the same image
    refiner. A re-detected corner is kept only if it passes the same test as
    the corners validation keeps: it must lie within
    `corner_validation_threshold_rel × px_per_square` of its board-predicted
    position. Otherwise it is dropped.
  - **Effect on real ChArUco images.** The fix removes the multi-pixel outliers
    re-detection produced and improves held-out reprojection on the views it
    touches. Frames where no corner needed re-detection are unchanged.
- **A re-measured ChArUco corner kept the rejected corner's `score`.** When a
  corner is re-detected near its marker-predicted position, its `position`
  and `position_covariance` were replaced but its `score` was not, so
  duplicate resolution by score could favour the wrong measurement. The score
  is now the re-detection's ChESS response.
- **The topological grid builder's cell-size estimate depended on hash
  order**: an `f32` mean summed in `HashMap` iteration order, which varies
  between processes, fed the validation thresholds. It now sums in a fixed
  order; results are unchanged on the regression datasets.
- **The bench and studio reported covariances for images they had upscaled
  themselves.** A dataset entry's `upscale` resamples the snap before the
  corner detector sees it, so the noise is correlated and the covariance (and
  `DetectionQuality`) described interpolated pixels. Those snaps now run with
  the covariance off, as the corner detector's own `upscale` does.
- **WASM `diagnose_*` functions returned ES `Map`s**, not the plain objects
  their typings declare: `result.result` / `result.diagnostics` were
  unreachable without `.get(...)`. Every WASM function now returns plain
  objects for maps.
- **WASM absent values were `undefined`**, though the typings declare
  `T | null` (e.g. `LabeledCorner.id`, `position_covariance`). Every absent
  value is now `null`, as in the JSON and Python outputs; code that tested
  `=== undefined` must test `== null`.
- WASM typings: `ChessRefiner` (and its deprecated alias `RefinerConfig`) and
  `UpscaleConfig` now describe the externally tagged JSON the entry points
  actually accept (`{ saddle_point: {...} }`, `"disabled"` / `{ fixed: k }`),
  not a `{ kind, ... }` / `{ mode, ... }` shape they rejected. The schema
  cross-check now compares referenced type names and tagged-union variants and
  requires every schema property to be declared.

## 0.15.5

A patch: ChArUco and marker-board corners are labelled correctly when the
board appears turned by more than 45°. Upgrade if you detect boards that can
be seen rotated. Serde shapes are unchanged; the returned `alignment`'s
translation changes for rotated boards (below). The C ABI is unchanged at
5.0.0; `projective-grid` is unchanged at 0.14.2.

### Added

- **`calib_targets_core::cell_to_corner_alignment`**: the corner alignment
  implied by a cell alignment (same linear part, translation shifted by the
  rotation's corner offset).

### Security

- `calib-targets-ffi` moves to `zip` 9 (RUSTSEC-2026-0367, -0368, -0369).
  The advisories concern `ZipArchive::extract`, which nothing here calls (the
  crate only writes its release archives), but 8.x has no patched release.

### Fixed

- **ChArUco and marker-board corners were labelled one square off whenever the
  board appeared turned by more than 45°.** The chessboard stage canonicalises
  its grid to the image axes, so such a board reaches the matchers as a
  non-identity rotation. Both matchers resolve that rotation by matching
  *cells* (a marker square, a circle square), each named by its top-left
  corner, and then applied the cell alignment to the *corners* unchanged; but a
  rotated cell's top-left lands on another corner of its board cell. Every
  corner id, grid label and `target_position` was off by one square (both axes
  at 180°), the outermost row or column lost its id, and
  `CharucoDetection::alignment.apply(marker.gc)` no longer named the marker's
  square. The 0° case, the only one the round-trip tests rendered, was
  unaffected. The new `calib_targets_core::cell_to_corner_alignment` converts a
  cell alignment to its corner alignment (it shifts the translation by the
  rotation's offset: `(0, 1)` for `GRID_TRANSFORMS_D4[1]`, `(1, 1)` for `[2]`,
  `(1, 0)` for `[3]`, and the matching offsets for the reflections), and
  `CharucoDetector` and `MarkerBoardDetector` now report that. The returned
  alignment's translation therefore changes for rotated boards; its linear part
  does not. `tests/rotated_roundtrip.rs` in `calib-targets-print` renders both
  boards at 0°, 30°, 90°, 100°, 180° and 270° and checks every labelled corner
  against the drawn geometry. PuzzleBoard does not go through a cell
  alignment.

## 0.15.4

A patch: JSON Schemas for every config the npm package accepts, so a
schema-driven form can edit them. Nothing is removed or renamed and no serde
shape changes. The C ABI is unchanged at 5.0.0; `projective-grid` moves to
0.14.2 (below) and must be published before the workspace crates.

### Added

- **JSON Schemas in `@vitavision/calib-targets`.** The package now ships
  `schemas/chess_config.json` (the `DetectorConfig` the detectors and the
  `chess` field of the compound params take), `chessboard_params.json`,
  `charuco_params.json`, `marker_board_params.json`, `marker_board_spec.json`
  (the argument of `marker_board_sweep_for_board`), `puzzleboard_params.json`
  and `printable_target_document.json` (the argument of
  `render_target_bundle_json`). The `*_sweep_*` presets and `detect_*_best`
  take a plain array of the matching params type, so they need no file of
  their own. Field descriptions carry units (`x-unit`: `px`, `mm`, `rad`,
  `deg`, `dpi`) and the ranges the code enforces. `aruco::Dictionary`, which
  serialises as a name, is a closed `enum` of every built-in dictionary name,
  generated from the table the deserializer reads. The files are consumed by
  deep import (`@vitavision/calib-targets/schemas/<name>.json`); the package
  has no `exports` map.
- **`schemars` feature** (off by default) on `projective-grid` (0.14.2),
  `calib-targets-aruco`, `-chessboard`, `-charuco`, `-marker`, `-puzzleboard`,
  `-print` and the `calib-targets` facade (which forwards to all of them and,
  through `calib-targets-core`, to `chess-corners/schemars`). It derives
  `schemars::JsonSchema` on the config types and adds no dependency to a build
  that leaves it off.
- **`cargo xtask emit-schemas [--check]`** writes `schemas/`; CI runs `--check`
  so the committed files cannot drift from the types. Its tests validate every
  value behind the wasm `default_*` and sweep functions, every printable target
  kind and `testdata/printable/*.json` against the schemas, round-trip every
  dictionary name, and require invalid documents (unknown fields, out-of-range
  values, a bad dictionary name) to be rejected.
- **`crates/calib-targets-wasm/tests/check-schema-keys.mjs`** checks the
  hand-written `typescript-extras.d.ts` interfaces against the schemas
  (every declared key exists, every required key is declared). It found
  `TopologicalParams.min_corners_for_component` missing from the declarations;
  that field is added.

### Changed

- **`chess-corners` 1.3.** The schema of `DetectorConfig` comes from
  `chess-corners`' own `schemars` feature, which first ships in 1.3.0.
- `.gitattributes` normalises text files to LF so the generated schemas compare
  byte-for-byte on every platform.

## 0.15.3

A patch: nalgebra is now `>=0.34, <0.36` instead of `0.35`, in every crate
including `projective-grid` (0.14.1). A project whose other dependencies still
pin nalgebra 0.34 (calibration-rs, through tiny-solver) can now depend on
calib-targets and keep a single nalgebra, so `Point2`/`Isometry3` values cross
between the two without conversion. Nothing else changes. This workspace's own
lockfile stays on 0.35; CI job `nalgebra-0-34` builds and tests it on 0.34. The
C ABI is unchanged at 5.0.0.

## 0.15.2

A patch: one function and the two types it returns are added, nothing else
changes. The C ABI is unchanged at 5.0.0; `projective-grid` is unchanged at 0.14.

### Added

- **`calib_targets_print::board_primitives`** returns a target's printed
  pattern as filled shapes in board space (millimetres from the board's
  top-left corner, x right, y down — the frame of
  `ResolvedTargetPoint::position_mm`). It is the list the SVG, PNG and DXF
  renderers already draw, without the page and debug annotations, so a
  consumer can build the pattern as geometry (a mesh board for synthetic
  rendering) instead of sampling a raster. `Primitive` and `Fill` become
  public (`#[non_exhaustive]`) to carry it. Additive: nothing is renamed.

## 0.15.1

A patch, and the test it passes is the one 0.15.0 failed: nothing is removed and
nothing is renamed. Two `#[non_exhaustive]` enums gain a variant — `TargetKind`
and the printable `TargetSpec` — which a downstream crate already had to match
with a wildcard, and every other change is a new name beside the existing ones.
A consumer pinning `0.15` picks this up with `cargo update`. The C ABI is
unchanged at 5.0.0; `projective-grid` is unchanged at 0.14.

It adds a target that no release before it could express: the **PuzzlePole**, the
PuzzleBoard pattern wrapped round a cylinder (Zach & Stelldinger,
[arXiv:2511.19448]). It is the first target here that stays identifiable through
a full 360° of viewing directions, and the first whose detected corners carry a
**3-D** object point rather than a point on a plane. The library's job ends at
the correspondences; PnP stays with the caller.

The pole is a module inside `calib-targets-puzzleboard`, not a crate, because it
is the *same decoder*. One fact forces everything else about it: at a seamless
period the 501×501 master repeats exactly **two** piece rows, and the decode
window spans more than three — so a seam-crossing window matches no master
position at all, and a pole is decoded against its own `p`-periodic code stripe
instead. Change where the code lives and the rest of the pipeline — ChESS front
end, grid assembly, edge sampling, period-3 consensus — is shared code rather
than a fork.

Three findings are worth naming because they are the kind that ship silently:

- The paper's period-36 entry does **not** close on the shipped author maps.
  `start y = 325` fails the seam predicate; `327` satisfies it. The other six
  rows of Table 1 reproduce byte-exactly. The table here is re-derived from
  `map_b.bin` on every test run rather than transcribed.
- Storing a start row reduced `mod 167` names a *different physical board* for
  four of the seven periods: `map_a` is indexed `mod 3` and the checkerboard
  colour `mod 2`, and 167 is neither even nor a multiple of 3. Start rows are
  stored absolute.
- A pole cannot show one corner twice, so a duplicate index is refused. This
  surfaced as 275 corners carrying 264 ids — eleven duplicates, exactly the
  interior axial column count, which is one whole circumference row: the
  printable strip's overlap piece.

[arXiv:2511.19448]: https://arxiv.org/abs/2511.19448

### Added

- **PuzzlePole targets.** `PuzzlePoleSpec`, `PuzzlePoleParams`,
  `PuzzlePoleDetector` and `PuzzlePoleDetection` in
  `calib-targets-puzzleboard`'s new `pole` module, with
  `detect_puzzlepole`, `_with_corners`, `_best` and `_from_gray_u8` on the
  facade. A `PuzzlePoleCorner` carries three positions and they are not
  interchangeable: `position` in the image, `surface_position` on the unrolled
  strip, and `object_position` in the pole's 3-D frame.
  `PuzzlePoleDetection::correspondences()` pairs the first and last for a PnP
  solver.
- **`TargetKind::PuzzlePole`.** `LabeledCorner::target_position` is unchanged and
  still two-dimensional — it carries the unrolled surface coordinate, so a pole
  detection flows through every existing carrier, serde shape and binding. The
  new variant is what tells a consumer the 3-D point is available on the typed
  corner.
- **The seven seamless circumferences, derived rather than transcribed.**
  `SUPPORTED_PERIODS` holds all 35 `(period, start row)` pairs that close on the
  shipped maps; `PuzzlePolePeriod::piece_size_for_diameter` inverts the relation
  when the tube is what you already have. `PuzzlePoleSpec::distinct_poles`
  enumerates the poles that share no corner with each other, reproducing the
  paper's counts (71 at six pieces tall, 23 at twenty).
- **A printable wrap strip.** `TargetSpec::PuzzlePole` in `calib-targets-print`,
  with `calib-targets init puzzlepole` / `gen puzzlepole` on both CLIs, and
  helpers in the Python and WebAssembly bindings. The strip prints two pieces
  longer than it wraps: the overlap is trimmed through the *middle* of the end
  pieces, because a code dot sits on the joint.
- **The full Python detection surface.** `detect_puzzlepole`,
  `detect_puzzlepole_with_corners`, `detect_puzzlepole_best`,
  `default_puzzlepole_params`, and the `PuzzlePoleSpec` / `PuzzlePoleParams` /
  `PuzzlePoleDecodeConfig` dataclasses. `PuzzlePoleParams.sweep_for_pole`
  delegates to Rust, so the two surfaces cannot search different configuration
  spaces.
- **A renderer you can run.** `cargo run -p calib-targets-puzzleboard --example
  render_puzzlepole` casts a ray at an analytic cylinder per pixel and evaluates
  the pattern at the surface point, then decodes what it drew. It is the same
  renderer the end-to-end tests assert against, so the book's figure is the image
  under test.
- **A Diátaxis split of the book**, with a PuzzlePole tutorial, a how-to for
  printing and wrapping one, and a "choose a target" page. `Data and Tools` was
  rewritten from prose into runnable commands.
- **`scripts/regen-book-figures.sh`.** Every generated figure is drawn from the
  shipped code maps through the real renderer, so a figure cannot drift from what
  it illustrates; `--check` fails on a stale one.

### Fixed

- **`calib-targets-puzzleboard`'s crate docs stated the two code maps backwards**
  — map A described as the horizontal-edge family and B as the vertical, while
  the code and `code_maps` say the opposite. Precisely the document anyone
  implementing against this crate would read first.
- **The Python typing generator read `src/lib.rs` and nothing else.** A
  `#[pyfunction]` in any other module produced a `_core.pyi` silently missing it
  — and `--check` passed. It now globs `src/*.rs` and accepts `pub(crate) fn`.
  The bug was invisible while there was only one file.
- **The book and `cargo doc` now gate on the pull request.** They ran only after
  merge, in a workflow that reverts nothing, so a broken `SUMMARY.md`,
  `{{#include}}` or intra-doc link reached `main` with every PR check green.
- **The light-theme favicon referenced by `README.md` did not exist**, so the
  logo was broken for default-theme viewers.
- Three "— TODO" entries in the changelog archive index (0.7.x, 0.8.x, 0.9.x)
  now say what those releases did.

## 0.15.0

A minor, not a patch, and the reason is narrow: three fields were **removed**
from public structs. `#[non_exhaustive]` stops a downstream crate constructing
or exhaustively destructuring them, but it never stopped reading a field, and
`#[serde(deny_unknown_fields)]` turns a stored JSON config that still names one
into a deserialization error rather than a silent ignore. That is the whole
patch-vs-minor test, and it fails.

Everything else in here would have been a patch. The blast radius is the
marker-board detector, its printable model, and the bindings that mirror them —
a consumer who does not use `calib-targets-marker` or `MarkerBoardTargetSpec`
sees a version bump and nothing else. `projective-grid` is unchanged at 0.14.

What it fixes is a false positive, which the workspace contract does not
tolerate at any severity: a marker board rendered with `inner_square_rel` above
~0.3 could resolve a board frame 90 or 180 degrees rotated while reporting
three clean circle matches and no error. A miss is recoverable; a rotated frame
puts a wrong `(i, j)` on every corner and is not. Reproducing it turned up two
independent defects that had to line up, and three more found in the same code
while tracing them — including a default circle layout that rendered three
invisible markers, and a fully detected board silently dropping the board ids of
its last row and column.

Upgrading: [`docs/migrations/0.15.0.md`](docs/migrations/0.15.0.md). C ABI
consumers must **relink**, not just recompile — the ABI goes 4.0.0 to 5.0.0.

### Fixed

- **A marker board with `inner_square_rel` above ~0.3 could resolve a board
  frame 90 or 180 degrees rotated, silently** ([#96]). The detector reported
  three clean circle matches and no error while every corner carried a wrong
  `(i, j)` label — the exact failure the three circles exist to prevent. A
  rotated frame is unrecoverable downstream, so this was a contract violation,
  not a tuning matter.

  Two independent defects had to line up, and both are fixed:

  **The circle scorer had no shape term.** It compared the mean intensity on a
  disk-radius ring against the mean on an outer ring — a pure light-versus-dark
  *level* test that accepts any centred blob of roughly the right size. The
  white square inset that `inner_square_rel` draws inside every black square is
  exactly such a blob, so every black square on the board scored as a white
  marker disk. On the reported board the candidate count went from 3 to 7 (six
  white, capped by `max_candidates_per_polarity`, plus the one black circle),
  and the real markers could be outranked by insets whose disks were cleaner
  than their own.

  The scorer now also requires the candidate to be *round*. A disk is radially
  symmetric about the cell centre at every radius; an axis-aligned square is
  not — it straddles a probe ring of radius `p` exactly when its half-side lies
  in `(p / sqrt(2), p)`, and there it modulates the ring 4-fold. Sampling a
  ladder of eleven probe rings from `0.50 r` to `2.02 r` and measuring the
  4-theta harmonic *minus* the 2-theta one catches every inset size that could
  alias, and catches nothing else: a square reads `0.45..0.64` of the disk-ring
  contrast, while a disk reads `0` at every radius, whatever its printed
  diameter, and so does a foreshortened one — perspective makes an ellipse,
  whose pattern is 2-fold, so its 4-theta content is only the overtone of a
  larger 2-theta one and subtracts away. The cut sits at `0.20`, midway between
  two derived values rather than fitted to a frame. Each `CircleCandidate` now
  reports what the gate measured, as `squareness`.

  **Frame resolution scored the wrong thing.** Circles were matched first — by
  distance between a board cell index and a detected cell index, which presumes
  the very translation the alignment was supposed to establish — and the
  alignment then picked, per transform, the highest *contrast-weighted*
  translation bucket, with the inlier count only a tie-break. Two bright false
  candidates could therefore outvote three real ones, and ties resolved by
  `HashMap` iteration order, so the answer was not even deterministic.

  It is now hypothesis-and-verify, the shape the ChArUco and PuzzleBoard
  anchoring paths already use: every `(rotation, translation)` pinned by one
  circle-to-candidate seed is enumerated, deduped, and scored by how many
  expected circles it explains exactly. Only the four **rotations** are
  searched, not the eight dihedral transforms — a camera imaging the printed
  side of an opaque board cannot produce a reflection, so including them only
  lets unreachable hypotheses compete (`GRID_TRANSFORMS_C4`, the same move
  PuzzleBoard made in #88). A frame is accepted only when it explains at least
  `min_offset_inliers` circles **and** strictly beats every other frame;
  otherwise the new `MarkerBoardDetectError::AlignmentAmbiguous` says so.

- **`MarkerBoardTargetSpec::default_circles` returned three invisible
  circles on any board whose centre cell has odd parity** — a 6x8 board among
  them, where it emitted the exact polarity inverse of every shipped fixture.
  The renderer draws the requested colour without checking the square
  underneath, so a white disk on a white square renders nothing at all. The
  default L is now anchored on an even-parity cell, and
  `validate_marker_board_spec` rejects any circle that matches its square with
  `PrintableTargetError::InvisibleCircle`. `MarkerBoardSpec::default()` on the
  detector side carried the same inconsistency — cells `(3, 2)` and `(2, 3)`
  share a parity but were given opposite polarities — and now matches.

- **The inner-square inset is no longer painted under a marker circle.** It is
  drawn in the same white a marker disk needs, so leaving it in merged the two,
  and once `inner_square_rel` reached `circle_diameter_rel` it swallowed the
  disk whole. Marker cells are now exempt, exactly as an ArUco marker's bit
  cells already were.

- **A fully detected marker board dropped the board id and `target_position`
  of its last row and column** — 13 of 48 corners on a 6x8 board. A circle
  layout names *squares*, so the resolved frame labelled corners `1..=cols`,
  outside the board's own index range, and left the labelled set's bounding-box
  minimum at `(1, 1)` rather than `(0, 0)`. The frame is now shifted onto the
  inner-corner indexing every other surface uses, and `target_position`
  measures from the board's outer corner, matching the printable spec's
  `resolved_points`.

### Changed

- **`CircleMatchParams::min_offset_inliers` now defaults to `3`** — the whole
  layout — rather than `1`. One circle is consistent with all four rotations
  and cannot determine an orientation however clean it looks; two leave no
  redundancy to check a wrong pairing against. This costs nothing on a board
  where all three markers are visible and costs recall on one where they are
  not, which is the acceptable half of the detection contract.

- **The printed disk diameter lives on the board, not in the scorer's tuning.**
  `MarkerBoardSpec` gains `circle_diameter_rel` (default `0.5`) and
  `CircleScoreParams` loses `diameter_frac`. They were the same physical
  quantity stated twice, and the copies could disagree: a board printed at
  `circle_diameter_rel: 0.45` was probed at `0.5`, putting every radius the
  scorer uses — the shape gate's included — 11% off. `MarkerBoardSpec` also
  stopped dropping the value when converted to a printable spec.

### Breaking

Detector-side marker-board API only. Nothing outside `calib-targets-marker`,
its printable model, and the bindings that mirror them is affected.

- `CircleScoreParams::diameter_frac` removed; use
  `MarkerBoardSpec::circle_diameter_rel`.
- `CircleMatchParams::max_distance_cells` and `CircleMatch::distance_cells`
  removed. Both encoded the pre-alignment cell-distance idea the frame sweep
  replaced; after it, a match is an exact integer coincidence, so the fields
  could only ever have reported a constant.
- `CircleMatch::with_match` drops its `distance_cells` argument.
- `MarkerBoardDetectError` gains `AlignmentAmbiguous`; the enum is
  `#[non_exhaustive]`, so a consumer with a wildcard arm is unaffected.
- `MarkerBoardDiagnostics` gains `alignment_runner_up_inliers` and
  `alignment_ambiguous`; `CircleCandidate` gains `squareness`.
- `PrintableTargetError` gains `InvisibleCircle`. A previously accepted spec
  whose circle polarity contradicts its square is now rejected — it was
  rendering an invisible marker.
- **C ABI 4.0.0 -> 5.0.0.** `ct_marker_board_layout_t` gains
  `circle_diameter_rel`, `ct_circle_score_params_t` loses `diameter_frac`, and
  `ct_circle_match_params_t` loses `max_distance_cells` — three
  struct-layout-breaking changes.

[#96]: https://github.com/VitalyVorobyev/calib-targets-rs/issues/96

## 0.14.1

A patch: one additive field on three printable-target specs, and nothing else. No
type removed or renamed, no existing document's serialization changed, the C ABI
unchanged at 4.0.0. A consumer pinning `0.14` picks this up with `cargo update`
and needs no manifest edit.

It finishes what 0.14.0 started. That release removed most of the reason a second
implementation of the printable-target geometry existed downstream — the binding
was narrower than the library, so an application needing a page or a margin had
to rebuild the renderer. This removes the last one: the white square inset that
the downstream generator's laser-calibration boards have always carried, and that
no document round-tripped through this library could express. The fork can now be
deleted rather than kept in sync, which is the point — it was a drifting fork
that shipped its ChArUco markers rotated 180 degrees.

### Added

- **`inner_square_rel` on `ChessboardTargetSpec`, `CharucoTargetSpec` and
  `MarkerBoardTargetSpec`.** vitavision's own printable-target generator
  draws a white square inset centred inside every black square — a real,
  shipped feature of its laser-calibration boards — and nothing in
  `calib-targets-print` could express it, so a document round-tripped
  through this library lost the inset entirely. That gap was the *last*
  reason a second implementation of the printable-target geometry existed
  downstream, and that fork is the one that shipped ChArUco markers rotated
  180° — a fork that has to reimplement geometry can drift, and did.

  The new field is a fraction of the square side in `[0.0, 1.0)`; `None`
  (absent) and `Some(0.0)` both mean no inset — the two are equivalent
  because the downstream generator always sends an explicit number with `0`
  meaning "off", and accepting it outright avoids a footgun. `1.0` and above
  are rejected (`PrintableTargetError::InvalidInnerSquareRel`): at `1.0` the
  inset erases the square it is cut from entirely. The inset draws *inside*
  a square — it never moves a corner intersection, so `resolved_points()` is
  provably identical with and without it.

  It applies to chessboard, ChArUco and marker-board targets, never to
  puzzleboard, and on a ChArUco board only to the plain black checker
  squares — never to an ArUco marker's bit cells. Additive on three
  `#[non_exhaustive]` structs with a serde default
  (`skip_serializing_if = "Option::is_none"`), so every existing document
  and fixture serialises byte-identical to before; each spec gains a
  `with_inner_square_rel` builder.

  The renderer gained a new `RectWithHole` scene primitive rather than an
  overlaid white rectangle on top of the black square. The distinction
  matters only for one output format, but matters completely there: the DXF
  writer — the chrome-on-glass photolithography handoff — filters the scene
  down to black-fill primitives and drops every white one, so an overlaid
  white rect would render correctly in the SVG and PNG previews and
  *silently produce a solid black square* in the DXF a fab actually cuts
  from. `RectWithHole` carries the hole as an explicit second shape: the DXF
  writer now emits it as a second closed `LWPOLYLINE`, wound clockwise
  (reversed relative to the enclosing square's counter-clockwise winding) —
  the conventional even-odd-fill signal for a boundary void — instead of
  dropping it.

  The open question the backlog raised — whether the inset's four extra
  corners per cell enter the detected grid, and so whether the spec needs to
  state a supported range rather than accept any value — was settled by
  measurement rather than argument. Inset boards were rendered, rasterised
  and run back through the real chessboard and ChArUco detectors at
  `inner_square_rel` 0.0 / 0.3 / 0.5 / 0.7 / 0.9: corner count, labelled grid
  extent, marker count, marker ids and marker rotations are identical at
  every value (48 corners over `i` 0..7, `j` 0..5 for a 6x8 chessboard; 25
  corners and 8 markers at rotation 0 for a 6x6 ChArUco board). ChESS fires
  on saddle / X-junctions, and an inset corner is an L-corner. No range
  restriction beyond the geometric `rel < 1.0` bound is therefore warranted.

  Mirrored in every binding-parity surface per `docs/development/conventions.md`:
  the WASM `typescript-extras.d.ts` (and its construction-check fixture),
  the Python dataclasses in `calib_targets.printing` (`to_dict` omits the
  key when unset, so the Rust round trip stays byte-identical), and the
  Rust and Python CLIs (`--inner-square-rel` on the chessboard, ChArUco and
  marker-board `init`/`gen` subcommands).

## 0.14.0

Additive on every published surface — no type removed or renamed, the C ABI
unchanged at 4.0.0 — with one behaviour change, named in the
[0.14 migration guide](docs/migrations/0.14.0.md).

The release is aimed at one thing: making a downstream reimplementation of the
printable-target geometry unnecessary. A generator that reimplemented this
library's ChArUco conventions shipped its markers rotated 180°. The library was
right — which OpenCV ground-truth tests now prove independently, rather than
against our own output — and the interesting question was why a second
implementation existed at all. It existed because the binding was narrower than
the library: the WASM surface could not express a page, a margin, or a
`border_bits`, so an application needing any of them had to rebuild the
renderer. It can now hand over the same `PrintableTargetDocument` the CLI reads.

Two defects underneath turned out to be the same shape — one physical property
of the printed board described in two places, with nothing keeping the two in
agreement. The ChArUco marker border ring is now stated by the board spec and
derived everywhere else. The printable circle in the TypeScript declarations
now has a name of its own, because sharing one with the detector's circle
merged the two interfaces silently and left *neither* constructible.

Neither defect had a test that could have caught it, so both gained one. The
TypeScript declarations in particular gained the first enforcement their drift
contract has ever had — a fixture that *constructs* a value of every exported
shape, type-checked in CI. It found three further drifts on its first run.

Dependencies were refreshed wholesale (54 packages, MSRV re-verified at 1.91,
regression baselines unchanged), which also clears a yanked transitive crate
that had begun failing the supply-chain gate.

### Fixed

- **`border_bits` is now part of the ChArUco board description.**
  `CharucoBoardSpec` had no `border_bits` field. The printable spec has
  always accepted one, but `to_board_spec()` dropped it and the reverse
  conversion hardcoded the default, so the *only* statement of the ring width
  reaching the detector was `scan.border_bits` — a decode tuning knob, always
  1 unless a caller reached past the board spec to set it. The board's own
  description could not say how the board was printed. The ring is a physical
  property of the printed target, so the spec that describes the target now
  carries it.

  What that fixed is the description, not a decode failure: measured on a
  synthetic render, the board-level matcher still aligns a `border_bits = 2`
  or even `= 3` board while sampling it with a one-cell ring, because the
  inset sampling grid happens to land inside the payload either way. What is
  *not* accidental is everything computed from the ring — the border-score
  gate `min_border_score` scores cells that are not the printed border, and
  the diagnostics report a ring the board does not have. The tolerance is a
  coincidence of one inset value; the description being right is not.

  The field is additive on a `#[non_exhaustive]` struct with a named
  constructor and a `with_border_bits` builder, and it defaults to 1
  everywhere, so existing code, configs and board JSON are unaffected and
  the `border_bits = 1` output is byte-identical. `CharucoDetector::new`
  **derives `scan.border_bits` from the board unconditionally**: the two
  describe one physical fact, and a conditional repair cannot work here —
  the scan default is `1`, indistinguishable from a caller who meant 1, so
  `for_board` would have been the only construction path that agreed with
  its own board. Reassigning `params.board`, or deserialising a config that
  names the board and omits `scan` (the shape the Python bindings take), now
  samples the ring the board declares. Exposed on the Python
  `CharucoBoardSpec`; the C ABI is unchanged, deriving the board's value from
  the `scan.border_bits` field it already carried rather than adding a second
  field for the same fact.

  Setting `scan.border_bits` directly no longer has an effect inside a ChArUco
  detector — use `CharucoBoardSpec::with_border_bits`. See the
  [0.14 migration guide](docs/migrations/0.14.0.md).

  Also unifies the marker border ring predicate. The soft ChArUco sampler
  assumed a one-cell ring while the hard ArUco binarizer honoured
  `border_bits`; both now call one `is_border_cell` helper.

- **The `link-check` feature no longer fails to build.** `link_check`'s test
  helper built a `CharucoBoardSpec` with a struct literal, so it stopped
  compiling the moment that `#[non_exhaustive]` struct gained `border_bits` —
  and nothing noticed, because every crate's off-by-default features were built
  only by the release gate's `--all-features` run. It now uses the named
  constructor, which is what `#[non_exhaustive]` is for.

  CI gained the check that would have caught it: one `cargo check --workspace
  --all-targets` over every *local* feature, deliberately excluding
  `ml-refiner`, whose `tract` ONNX runtime is the reason `--all-features` is too
  slow to run per-PR. It compiles in seconds and reproduces the break exactly.

### Added

- **`render_target_bundle_json(doc)` on the WASM surface.** The four
  `render_*_bundle` helpers each take a fixed argument list and wrap the target
  in a page sized to fit it. That is the right default for a preview, but it
  puts page size, orientation, margin and every spec field the helper does not
  name out of reach — a browser application printing on Letter, or wanting
  ChArUco `border_bits = 2`, or placing marker-board circles itself, could not
  express any of it and had to reimplement the renderer to get there. Which is
  how a second implementation of the bit and geometry conventions comes to
  exist downstream, and then drifts.

  The new entry point takes the `PrintableTargetDocument` the Rust API already
  models, so the WASM surface stops being narrower than the library behind it.
  It is the same `schema_version: 1` JSON the CLI reads and
  `testdata/printable/*.json` holds, so a document is portable between the CLI,
  the Rust API and the browser.

  Purely additive — the existing helpers are unchanged, and handing the new
  function the page one of them would have built returns a byte-identical SVG,
  so it is a superset rather than a second rendering path. `page` and `render`
  may be omitted, defaulting to A4 portrait / 10 mm margins / 300 DPI.

  `PrintableTargetDocument`, `PrintableTargetSpec`,
  `PrintableMarkerCircleSpec`, `PageSpec`, `PageSize` and `RenderOptions` are
  now declared in `typescript-extras.d.ts`. The printable circle needs a name
  distinct from the detector's `MarkerCircleSpec`: the two Rust types share a
  name across two crates, but the `.d.ts` has one flat namespace, and two
  same-named `interface` declarations there *merge* silently into one requiring
  the fields of both — which would have left both marker-board types
  unconstructible, the existing one included.

  Alongside it, `typescript-extras.check.ts` now *constructs* a value of each
  exported shape and is type-checked in CI beside the declarations. Checking
  the `.d.ts` alone proves it parses; only a construction proves the types are
  usable, and the hand-mirrored drift contract had no enforcement until now.
  It caught three further drifts in the same pass: `CharucoBoardSpec` was
  missing `border_bits`, `MarkerLayout` still offered a `"bottom_left"` variant
  the Rust enum does not have, and `marker_layout` was required in TypeScript
  while having a serde default in Rust.

- **`testdata/printable/*.json` is now covered by a test.** Those fixtures were
  only ever read by an example, yet they document the schema the CLI accepts —
  and, as of this release, the shape the WASM surface accepts too. Every fixture
  must deserialise and render, and the rendered SVG must carry the page the
  document asked for; nothing else proved an *authored* page block reaches the
  output, because the fixed-arity helpers always synthesise their own.

- **OpenCV conformance tests for ChArUco generation.** Every previous check
  on the printable path was self-referential — the golden DXF came from our
  own output, and the round-trip tests decode with a detector that shares
  the generator's bit convention — so a convention the workspace agreed on
  but OpenCV did not would have passed silently. Bit patterns and board
  layout captured from OpenCV are now frozen in
  `calib-targets-aruco/tests/opencv_ground_truth.rs` and
  `calib-targets-print/tests/opencv_charuco_conformance.rs`, asserted
  through all three output formats, with
  `tools/gen_opencv_charuco_truth.py` to regenerate them or identify an
  unknown board image. ChArUco also gains the render-to-detect round trip it
  was the only board family to lack.

- `crates/calib-targets-py/examples/generate_charuco_dxf.py` — a
  parameterized ChArUco DXF generator with `--dxf-only`, reporting board
  extent and marker bit-cell size before writing.

## Older releases

The full release history is preserved under
[`docs/changelog/`](docs/changelog/), grouped by minor-version family:

- [`0.13.x`](docs/changelog/0.13.x.md) — symmetric detector/free-function
  surface, `diagnose*` rename, PuzzleBoard decoder changes
- [`0.12.x`](docs/changelog/0.12.x.md) — API consolidation (canonical `GridTransform`),
  projectively self-consistent grid labels
- [`0.11.x`](docs/changelog/0.11.x.md) — API revision (naming family,
  advanced tuning knobs, feature-gated diagnostics)
- [`0.10.x`](docs/changelog/0.10.x.md) — `chess-corners` 0.10 migration
- [`0.9.x`](docs/changelog/0.9.x.md) — DXF printable output, C ABI 1.0
  `args`/`buffers` redesign, dead tuning knobs removed
- [`0.8.x`](docs/changelog/0.8.x.md) — `chess-corners` 0.8 and the
  `ChessConfig` re-export, mandatory final geometry check, topological
  grid pipeline
- [`0.7.x`](docs/changelog/0.7.x.md) — invariant-first chessboard
  detector rewrite
- [`0.6.x`](docs/changelog/0.6.x.md) — PuzzleBoard crate launch
- [`0.5.x`](docs/changelog/0.5.x.md) — single-config detector API,
  multi-component ChArUco, WebAssembly bindings
- [`0.4.x`](docs/changelog/0.4.x.md) — standalone `projective-grid`
  crate, hex grids, native C API hardening
- [`0.3.x`](docs/changelog/0.3.x.md) — printable-target tooling,
  C ABI / FFI crate, ChArUco recall improvements
- [`0.2.x`](docs/changelog/0.2.x.md) — Python bindings refresh,
  ChArUco false-corner fix
- [`0.1.x`](docs/changelog/0.1.x.md) — initial public releases
