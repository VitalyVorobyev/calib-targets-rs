# Changelog

All notable changes to `projective-grid` are documented here. This crate has
its own version and release cadence, independent of the surrounding workspace.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.15.1] - 2026-12-19

### Fixed

- `GridDimensions` bound a `LatticeKind::Square` detection up to the
  lattice's D4 symmetry: a component is accepted when its labelled span fits
  `width × height` in either axis order. The check used to run in the
  builder's provisional axis order, so sub-pixel noise decided whether a
  correct non-square labelling (e.g. 7 × 6) was refused with
  `GridError::DegenerateGeometry` (#159). A component that fits neither order
  is still refused. `LabelledGrid::dimensions` is reported in the returned
  labelling's axis order: the caller's order when the span fits it, otherwise
  transposed.

## [0.15.0] - 2026-11-24

Breaking: the D4 transform table is unified (and reordered) and
`GRID_TRANSFORMS_D4` is removed. Grid canonicalization is always
right-handed, component merge and validation are fixed, and a scale-free
local-shape check joins the topological wrong-label check.

### Breaking

- `expert::lattice::D4_TRANSFORMS` is the single D4 table and now has the
  alignment-search order (identity, rotations as powers of
  `(u, v) -> (v, -u)`, then the reflections); entries 1 and 3 swapped places,
  and `LatticeKind::Square.symmetry_transforms()` follows. Code that indexes
  the table or stores a transform index must re-check it.
- `expert::lattice::GRID_TRANSFORMS_D4` is removed; use `D4_TRANSFORMS`
  (same values, same order).

### Added

- `RejectedFeature`, `RejectionReason`, `CellTopology`, `ComponentMergeResult`,
  `ComponentMergeStats`, `EdgeShapeParams`, `EdgeShapeDiagnostic` and the
  sealed `Float` trait are nameable from the public API.

### Fixed

- `LabelledGrid::normalize` always yields a right-handed frame: among the four
  handedness-preserving D4 transforms it picks the one whose axes best align
  with image `+x` / `+y`, instead of choosing the transpose from one
  coordinate comparison (which could mirror a sheared grid).
- Component merge folds the smaller component into the larger, with
  deterministic tie-breaks; `estimate_homography` solves the DLT in `f64`;
  hole filling ignores diagonal-only candidates; local-homography bases skip
  three collinear points; the line-fit eigenvector is cancellation-safe.
- The topological wrong-label check gains a scale-free local-shape criterion
  (gross continuation kinks and degenerate quads) that runs on components of
  any size and also removes the dangling frontier leaf of a kink.

## [0.14.6] - 2026-11-22

Additive: two expert exports that target detectors share with the crate. No
existing API changes, and no label or position moves.

### Added

- `expert::lattice::GRID_TRANSFORMS_D4`: the D4 group in alignment-search
  order (identity, rotations as powers of `(u, v) -> (v, -u)`, then the
  reflections), the order component merge breaks ties in. Target detectors
  that enumerate board alignments can share it, so a transform index means
  the same thing everywhere.
- `expert::component::{median_edge_length, max_axis_median_edge_length}`: the
  upper-median cell-size estimators of a labelled component that component
  merge uses, for detectors that size their own recovery stages.

### Changed

- Label rebasing and the component cell-size estimators each have one
  implementation; every caller keeps its statistic, fallback and summation
  order.

## [0.14.5] - 2026-11-17

### Changed

- **Neighbour queries no longer depend on `kiddo`.** `kiddo` depends on
  `generator` on x86_64 and aarch64, whose build script compiles C and
  assembly with `cc`, and it compiled `tracing-subscriber` into every build.
  The crate now answers its radius and k-nearest queries from its own static
  kd-tree (one array, median splits, no dependencies); grid detection runs at
  the same speed, and the hex benchmarks about 20% faster. Hits are ordered by
  distance, then index, including a tie at the k-th place, so labels do not
  depend on the tree layout. No API change.
- **Hex labels are orientation-preserving.** Hex `(q, r)` labels were
  documented only up to a D6 automorphism, which includes reflections, and in
  practice every hex labelling came out mirrored: the walk seeded its first
  triangle in Delaunay winding order, which is the opposite of the
  `LatticeKind::Hex` model basis in the (x right, y down) image frame. The
  seed is now assigned by the sign of its image area, so `det(model → image)`
  of every hex `LatticeFit` is positive — the handedness square labels
  already have — and only a rotation within D6 plus a translation remain
  free. A consumer that un-mirrored hex labels itself must stop doing so;
  positions, the labelled set and the fit residuals are unchanged.

### Fixed

- **A missing corner no longer costs the whole square board.** The square
  quad walk had the same all-or-nothing rule as the hex walk: a quad that
  spans a missing corner labels its far corners one cell off, and the
  resulting conflict discarded the component. It gets the same gate — a
  shared edge is walked only when the neighbour's far corners lie within half
  a cell of the one-step continuation, in both quads' frames — and the same
  rule for the components left over. On a synthetic 1,225-point perspective
  board, about one in six placements of two neighbouring holes left nothing
  labelled; none does now.
- **A missing point no longer costs the whole hex board.** Under perspective,
  a Delaunay triangle that spans a missing lattice point can pass the angular
  cell test. Walking into it labels its apex one lattice step off; the walk saw
  the resulting label conflict and discarded the entire connected component,
  so one or two holes could leave a 1,200-point board with nothing labelled.
  The walk now crosses a shared edge only when the neighbour's apex lies
  within half a lattice step of the image parallelogram completion (measured
  in both triangles' affine frames; half a step is where another lattice node
  becomes as close), so a hole-spanning triangle costs its own edges. The
  triangles it leaves behind, which label each other in a wrong, coarser
  frame, are rejected because a larger component's cell refuses them across a
  shared edge; a component that adds no feature to a larger one is dropped as
  well. A conflict that survives the gate still drops its component. On a
  synthetic 1,241-point perspective hex board, every placement of two
  neighbouring holes away from the border now costs exactly those two points
  (before, about one in ten placements labelled nothing), and 5 % random
  holes label over 98 % of the reachable points (before, under 1 %), every
  label checked against ground truth.
- **The lattice fit is exact on exact data.** `estimate_projective` (and so
  every `LatticeFit` and `check_consistency`) solved an `f32` DLT with
  `h33 = 1` and no conditioning; on a 1,239-point board with image
  coordinates in the thousands of pixels it left up to ~3 px of residual on
  exact centres, so the default 2 px residual gate rejected correct labels. It
  is now a Hartley-normalised homogeneous DLT solved in `f64` (the same core
  as `estimate_homography`), with residuals at rounding level. The signature
  is unchanged; the result is still scaled to `h33 = 1`.

## [0.14.4] - 2026-10-30

### Added

- **`projective_grid::nalgebra`** re-exports the `nalgebra` the API is written
  in. The crate accepts `nalgebra` 0.34 or 0.35, so Cargo can resolve a caller's
  own `nalgebra` to the other one, and then that caller's points and matrices
  do not type-check against this API. A caller that builds them through
  `projective_grid::nalgebra` always matches.

## [0.14.3] - 2026-10-29

### Fixed

- **Clutter inside cells no longer costs cells.** The topological builder
  drops every usable feature none of whose Delaunay edges is a Grid edge — it
  belongs to no cell — and triangulates once more before pairing triangles
  into quads. Such a feature (clutter inside a cell) split the cell's triangle
  pair into a fan, and a few along a narrow strip of cells could disconnect a
  board. Removing a Delaunay vertex keeps every other triangle, so no cell is
  lost; the criterion is the cell test's own alignment test, so there is no new
  parameter. The diagnostics trace's per-corner `usable` flag now reports the
  pruned set, the features the final triangulation used.

## [0.14.2] - 2026-10-03

### Added

- **Optional `schemars` feature.** `TopologicalParams` and `LocalMergeParams`
  derive `schemars::JsonSchema` behind it, so the detector crates that embed
  them in their configs can publish a JSON Schema. Off by default; the API and
  the serde shape are unchanged.

## [0.14.1] - 2026-09-28

### Changed

- **nalgebra `>=0.34, <0.36`** instead of `0.35`, so the crate shares one nalgebra
  with dependents that still need 0.34. The API is unchanged; CI tests both ends.

## [0.14.0] - 2026-08-15

[#77]: https://github.com/VitalyVorobyev/calib-targets-rs/issues/77
[#78]: https://github.com/VitalyVorobyev/calib-targets-rs/issues/78

### Added

- **Lattice-orientation parity as a precision invariant.** A homography
  preserves orientation over any region that does not cross its vanishing line,
  which an imaged planar target never does. The sign of the local basis
  `e_u x e_v` is therefore the same at every cell of a correctly labelled
  component — for any viewpoint, focal length, or amount of smooth lens
  distortion. `drop_set` now always drops labels that violate it. This catches
  a sub-block glued in with a reflected axis, which reverses the sign while
  leaving edge lengths, edge directions and pixel separations plausible, so no
  first-order wrong-label check can see it. The criterion compares a sign and
  has no tolerance to tune.

### Fixed

- **Detection is deterministic for a fixed input.** `detect_grid` could return
  different labellings for byte-identical input in different processes — most
  runs labelling a 24 x 24 dot grid in full, roughly one in thirty dropping a
  whole component ([#77]). Three reductions over the labelled set read
  `HashMap` iteration order, which `std` reseeds per process: the
  boundary-extension BFS seeded its queue straight from the map and then
  claimed corners first-come-first-served, and `ensure_axes` and `cell_size_of`
  accumulated `f32` sums, which are not associative. All three iterate in
  sorted cell order now.

  A 144-regime sweep (perspective x rotation x noise x dropout) found one
  regime returning four different labellings over 40 repeats of the same input;
  after the fix every regime is repeat-stable. `tests/determinism.rs` guards it
  in-process — `RandomState` draws fresh keys per `HashMap`, so repeating a
  detection inside one process already varies hash order — and
  `examples/determinism_probe.rs` sweeps for new unstable regimes.

- **Hex recall under sub-pixel noise is now covered by a test.** [#78] reported
  an axis-aligned rectangular hex patch with no perspective term collapsing
  from 30 labelled cells to 12 under 0.1 px centre noise, against 0.10.1. It
  does not reproduce on this version: the same geometry labels every cell, with
  labels consistent with ground truth, from 0 to 0.5 px noise and across a
  10x spacing range. Every previous hex fixture carried a perspective term and
  a hex-*disc* shape, so the reported configuration was untested — it now has
  its own guard in `tests/detect_hex_positions.rs`.

### Changed

- **`merge_components_local` and `merge_components_local_for` take the
  components plus one shared `positions` slice; `ComponentInput` is removed.**
  Every component indexes the same corner array, so "the same corner appears in
  two components" is a well-defined question. The previous shape allowed each
  component its own index space, where it is not.
- **Both merge entry points keep the labelling injective in both directions.**
  One lattice coordinate holds one corner, and one corner sits at one
  coordinate. A candidate label violating either is skipped, leaving a gap
  rather than a duplicate: a gap costs recall, a duplicate is a wrong label a
  consumer cannot recover from. Previously only the coordinate direction was
  guarded, so a thin overlap could re-label a single corner at a run of
  coordinates.
- **`DropSet` is `#[non_exhaustive]`** and reports the parity drops separately
  as `orientation_drop`, so a caller can attribute them in its own trace.

### Migration

```rust
// before
let views: Vec<ComponentInput<'_>> = components
    .iter()
    .map(|labelled| ComponentInput { labelled, positions })
    .collect();
let merged = merge_components_local(&views, &params);

// after — components and positions are separate arguments
let merged = merge_components_local(&components, positions, &params);
```

Callers that built each component over its own `positions` slice must first
re-index them into one shared corner array. Matches on `DropSet` need a
wildcard arm.

## [0.13.0] - 2026-08-10

### Added

- A canonical affine `expert::lattice::GridTransform` containing the lattice
  kind, row-major integer matrix, and translation, with accessors,
  `with_translation`, determinant, application, Serde support, and fallible
  integer inversion.

### Changed

- D4 and D6 symmetry transforms and detector alignments now use the same
  representation. The former public `source_kind` and `matrix` fields become
  invariant-preserving accessors, and translation is now part of the explicit
  `{lattice,matrix,translation}` contract.
- The generic neighbour-midpoint predictor accepts ordinary nalgebra real
  scalar types so workspace square compatibility APIs can delegate to it.
- Reusable prediction, transform, and homography primitives remain in the
  curated `expert` composition namespace; the ordinary crate-root facade is
  unchanged.

### Fixed

- Removed local duplicates of modulo-π wrapping/distance helpers and a second
  D4 literal table.

## [0.12.0] - 2026-08-09

This is a pre-1.0 API consolidation release. Square `Oriented2` is the mature
path; Square `Positions` / `Oriented1` remain evidence-limited, and all Hex
paths remain experimental pending real-image campaigns.

### Added

- `(Hex, Oriented1)` detection. The measured physical axis family and its
  uncertainty are preserved while the two missing local families are inferred
  from six-neighbour chord evidence.
- An opt-in `diagnostics` feature with Rust-backed stage snapshots and rejected
  feature attribution, separate from ordinary detection results.
- Deterministic Hex fixtures covering perspective, modulo-π seams, noise,
  dropout, shuffled inputs, and near/off-lattice clutter.
- Criterion coverage for native square and Hex `Oriented1` detection.

### Changed

- `DetectionRequest::new` now takes only `(lattice, evidence)`. Optional
  dimensions and non-default parameters use the named `with_dimensions` and
  `with_params` builders.
- `DetectionParams` now exposes only stable ordinary configuration. Stage-level
  controls moved to `expert::DetectionTuning` and are attached with
  `with_advanced`.
- `detect_grid` and `detect_grid_all` return the mandatory `GridDetection`
  contract. Rejections and intermediate pipeline state moved to the opt-in
  diagnostics API.
- The public surface is organized around the ordinary facade, a curated
  detector-builder `expert` seam, and feature-gated diagnostics. Topological
  orchestration remains crate-internal.
- `projective-grid` now has an independent `0.12.x` version and is released by
  `projective-grid-vX.Y.Z` tags.

### Fixed

- Non-finite positions, axes, uncertainties, and invalid tuning are rejected
  with typed errors before triangulation instead of reaching geometry code.
- Fit and validation ordering is deterministic across input and map iteration
  order.
- Hex `Oriented3` treats axis slots as an unordered local set; matching no
  longer requires the same slot index at both endpoints of an edge.
- Square synthesized-axis recovery distinguishes fully measured from
  synthesized evidence without a cryptic boolean contract.

### Removed

- The unused `Evidence::CoordinateHypotheses` detection roadmap variant.
  Caller-proposed labels remain supported by the separate
  `check_consistency` task.
- Public `DetectionReport` / `GridSolution` diagnostics from the ordinary
  result path; their diagnostic information is available through the
  `diagnostics` feature.

### Migration

See [Road to 1.0](https://github.com/VitalyVorobyev/calib-targets-rs/blob/projective-grid-v0.12.0/crates/projective-grid/ROADMAP-1.0.md)
for the compact 0.11 → 0.12 request example, release process, readiness status,
and remaining stabilization work.

[Unreleased]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.15.1...HEAD
[0.15.1]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.15.0...projective-grid-v0.15.1
[0.15.0]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.14.6...projective-grid-v0.15.0
[0.14.6]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.14.5...projective-grid-v0.14.6
[0.14.5]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.14.4...projective-grid-v0.14.5
[0.14.4]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.14.3...projective-grid-v0.14.4
[0.14.3]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.14.2...projective-grid-v0.14.3
[0.14.2]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.14.1...projective-grid-v0.14.2
[0.14.1]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.14.0...projective-grid-v0.14.1
[0.14.0]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.13.0...projective-grid-v0.14.0
[0.13.0]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/projective-grid-v0.12.0...projective-grid-v0.13.0
[0.12.0]: https://github.com/VitalyVorobyev/calib-targets-rs/compare/v0.11.2...projective-grid-v0.12.0
