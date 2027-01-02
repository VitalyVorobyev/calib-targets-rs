# Algorithm Atlas

> The **what** of the detection stack: every atomic algorithm in the workspace,
> named once, with its home, its signature, and which pipelines use it.
> For the **how-they-compose** view see each crate's `docs/PIPELINE.md`
> (indexed in [`pipeline-maps.md`](pipeline-maps.md)).

This is a hand-maintained snapshot. When you add, remove, or move an atomic
algorithm, update this file and the owning crate's `docs/PIPELINE.md` in the same
PR (see [`README.md`](README.md#keeping-this-current)).

## How to read a node

Each row is one *atomic algorithm* — a self-contained computation with a clear
input→output, not glue. Anchors are written `file.rs::fn` (the function name is the
durable anchor; line numbers drift and are omitted except where pinned in prose).

**Crate shorthand:** `pg` = `projective-grid`, `core` = `calib-targets-core`,
`aruco` / `chess` / `charuco` / `puzzle` / `marker` = the matching `calib-targets-*`.

**Status key** (this is the load-bearing column — read it carefully):

| Badge | Meaning |
|---|---|
| ✅ **exercised** | On a shipping in-workspace detector's production path. |
| 📚 **library-only** | Reachable only through `projective-grid`'s public API (hex lattices, dot-grid / orientation-free evidence, the geometry-only recovery schedule). **No workspace detector calls it**; it is intended library scope — see [`projective-grid/docs/DESIGN.md`](../../crates/projective-grid/docs/DESIGN.md#production-path-vs-library-only-breadth). |
| 🧪 **diagnostic** | Trace/debug path only. |

---

## 1. Geometry primitives

The numerical bedrock: homography / projective fits and warps.

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Normalized DLT core (N≥4) | `pg geometry/homography.rs::estimate_homography_dlt` | src/dst point pairs → `Homography<F>` | Hartley-normalize → accumulate `AᵀA` → smallest-eigenvector → denormalize → scale-fix. The one DLT solver; both estimators below call it. | ✅ |
| Homography estimate | `pg geometry/homography.rs::estimate_homography` | src/dst point pairs → `Homography<F>` | 4-point solver for N = 4, the DLT core for N > 4. Local per-cell fits (validate, extension). | ✅ |
| 4-point homography | `pg geometry/homography.rs::homography_from_4pt` | 4 src + 4 dst → `Homography<F>` | Direct 8×8 LU solve on normalized points. | ✅ |
| Homography quality | `pg geometry/homography.rs::HomographyQuality::from_homography` | `Homography` → (cond, det, σ) | SVD condition number + determinant; **diagnostic only, scale-dependent**. | ✅ |
| Projective fit | `pg geometry/mod.rs::estimate_projective` | src/dst → `Projective2<F>` | The DLT core solved in `f64` whatever `F`; the lattice fit (`shared/fit.rs`) and the consistency check. | ✅ |
| Core homography alias (N≥4) | `core homography.rs::estimate_homography_rect_to_img` | src/dst → `Homography` | Re-export of the canonical `pg` normalized DLT under the detector-facing frame name. | ✅ (single implementation) |
| Perspective warp (gray) | `core homography.rs::warp_perspective_gray` | image + H + size → rectified image | Per-output-pixel inverse-map + bilinear sample. | ✅ |
| Grid-position prediction | `pg lattice/predict.rs::predict_grid_position` | labelled neighbours + lattice → predicted position | Average opposite-neighbour midpoints across the lattice's axis families. | ✅ (canonical) |
| Rebase to origin | `pg lattice/rebase.rs::rebase_to_origin` / `rebase_slice_to_origin` | labelled set → labelled set | Shift labels so the bounding-box minimum is `(0, 0)`; the one implementation behind every walk, merge, recovery and result normalisation. | ✅ |
| Component cell size | `pg shared/cell_size.rs::median_edge_length` / `max_axis_median_edge_length` / `mean_cardinal_edge_length` | labelled component + positions → pitch px | Upper median of all forward cardinal edges (merge, chessboard `cell_size`); larger per-axis median (chessboard booster scale); sorted-order mean over both edge directions (validation, recovery schedule). | ✅ |

Deep dive: homography conventions are documented in the canonical `pg`
implementation and the image-aware core adapter. `core` holds no second solver —
it wraps the `pg` one and adds only the image-domain extras.

## 2. Corner ingestion & feature prep

Turning raw ChESS corners into the generic features the grid engine consumes.

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| ChESS strength / fit prefilter | `chess pipeline/inputs.rs::topological_inputs` | `&[ChessCorner]` + thresholds → mask + `PointFeature`s | Drop weak / poor-fit corners; convert to pg features. | ✅ |
| Per-corner axis cache | `pg topological/axis.rs` | corner axes → cached unit dirs + informative flag | Precompute the two axis families per corner for cell-test. | ✅ |

## 3. Axis clustering (global direction prior)

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Global axis clustering | `pg cluster/mod.rs::cluster_axes` | weighted edge dirs → 2 centres + assignments | Undirected circular 2-means → the two dominant board axes. | ✅ |
| Undirected circular mean | `pg cluster/circular.rs::refine_2means_double_angle` | angle votes + seeds → 2 centres (mod π) | Accumulate `(cos2θ, sin2θ)`; the axes-only contract. | ✅ |
| Domain cluster adapter | `chess pipeline/cluster.rs` | corners → clustered corners + centres | Thin map between pg cluster output and chess stage/label enums. | ✅ (wrapper) |

## 4. Grid assembly — the topological builder

The sole grid builder (Shu/Brunton/Fiala axis-driven). Square is the shipped path;
hex is library-only. Canonical deep-dive:
[`algorithms/topological-grid-detection.md`](../algorithms/topological-grid-detection.md)
and [`chessboard/docs/PIPELINE.md`](../../crates/calib-targets-chessboard/docs/PIPELINE.md).

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Delaunay triangulation | `pg topological/delaunay.rs::triangulate` | points → half-edge mesh | `delaunator` wrapper (f64 internally for robustness). | ✅ |
| Axis-driven edge classification | `pg topological/classify.rs` | mesh + axis caches → Grid/Diagonal/Spurious per half-edge | Does an edge align with a corner axis family? | ✅ |
| Triangle-pair → quad | `pg topological/quads.rs` | triangles + classified edges → quads | Merge diagonal-sharing pairs into grid cells. | ✅ |
| Quad filter | `pg topological/filter.rs::apply_topological_quad_filter` | quads + degrees → filtered quads | Reject degree>4, extreme parallelograms, out-of-band cell sizes. | ✅ |
| Integer component labelling (walk) | `pg topological/walk.rs::label_components` | quads + positions → `(i,j)→index` per component | Flood-fill integer labels across edges whose far corners continue the lattice within half a cell; components a larger one refuses across an edge are dropped; rebase min→(0,0). | ✅ |
| Square assembly | `pg topological/square_detector/mod.rs::assemble_square_oriented2_components` | oriented features + params → merged labelled components | Drives delaunay→classify→quads→filter→walk→local merge; the chessboard seam (`expert::square::assemble_oriented2_components`). | ✅ |
| Square facade orchestrator | `pg topological/square_detector/mod.rs::detect_square_oriented2_all` | oriented features + params → `GridSolution`s | Square assembly + recovery schedule (synthesized axes) + validate → normalize → fit. | 📚 |
| Hex cell classification | `pg topological/hex.rs::classify_hex_cells` | mesh + hex axis caches → valid cells | Three-direction alignment + equilateral test. | 📚 |
| Hex axial labelling | `pg topological/hex.rs::label_components` | hex cells + positions → axial labels | Axial flood-fill with parallelogram completion, gated on the image completion within half a step; components a larger one refuses across an edge are dropped (no quad merge). | 📚 |
| Hex orchestrator | `pg topological/hex_detect.rs::detect_hex_oriented3_topological_all` | features → labelled hex components | Hex analogue of the square orchestrator + D6 merge. | 📚 |
| Trace-mode walk | `pg topological/trace.rs::build_grid_topological_trace` | quads → labels + trace | Alternate labeller for diagnostics. | 🧪 |

## 5. Orientation synthesis

Recover per-corner axes when the input has 0 or 1 trusted directions (dot grids,
circle grids, orientation-free chessboards). All **library-only** — every workspace
detector feeds native ChESS dual axes (`Oriented2`). Deep dive:
[`projective-grid/docs/ORIENTATION.md`](../../crates/projective-grid/docs/ORIENTATION.md).

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Synthesize dual axes (from positions) | `pg orient/mod.rs::synthesize_oriented2` | `&[PointFeature]` → `OrientedFeature<2>` | Per-corner mod-π 2-means over nearest-neighbour chords, seeded from the global modes; no inter-axis-angle constraint. | 📚 |
| Synthesize 2nd axis (from 1) | `pg orient/mod.rs::synthesize_oriented2_from_oriented1` | `OrientedFeature<1>` → `<2>` | Keep the trusted axis, recover the second (not assumed orthogonal). | 📚 |
| Synthesize triple axes (hex) | `pg orient/mod.rs::synthesize_oriented3` | `&[PointFeature]` → `OrientedFeature<3>` | Three-family generalisation for hex. | 📚 |

## 6. Component merge

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Local geometric merge | `pg shared/merge.rs::merge_components_local` | labelled components + shared positions → merged | Reunite components under D4 symmetry via shortest label-space edge; keeps the labelling injective in both directions. | ✅ |
| Shared-corner-index merge | `chess pipeline/recover.rs::merge_components_with_shared_corners` | two label maps → merged | Merge by shared *corner indices* under D4 (`GRID_TRANSFORMS_D4`, owned by `pg`); runs after the boosters and is followed by a second geometric merge. | ✅ (chess-local) |

## 7. Growth & recovery — the geometry-only engine

`projective-grid`'s grow/fill/extend/recover machinery. Chessboard composes the
`grow` + `fill` primitives in its own boosters; its builder seam
(`pg expert.rs::assemble_oriented2_components`) returns before any recovery, so it
never touches `extension`, `grow_extend`, or `recovery_schedule` — those drive the
library-only orientation-free path.

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Point index | `pg spatial.rs::PointIndex` | positions + item tags → radius / k-nearest hits | Static kd-tree in one array (median splits); hits ordered by `(d², item)`, a tie at the k-th place broken by item. Backs every neighbour query in the crate. | ✅ |
| BFS candidate search | `pg shared/grow/mod.rs::collect_candidates` | `PointIndex` + prediction + policy → ranked candidates | Radius search filtered by attach policy. | ✅ |
| Per-neighbour prediction | `pg shared/grow/predict.rs::predict_from_neighbours` | labelled neighbours → predicted px | Weighted average from K nearest labelled corners. | ✅ |
| Interior hole fill | `pg shared/fill.rs::fill_grid_holes` | labelled + bbox + policy → attached count | Enumerate empty cells in bbox+skirt, attach via the grow ladder. | ✅ |
| Chessboard boosters | `chess pipeline/boosters.rs::apply_boosters_with_directional_edge_scale` | component + policy → grown component | Wrap `fill_grid_holes` with a weak-cluster-rescue `SquareAttachPolicy`. | ✅ (chess-local) |
| Local-H boundary extension | `pg shared/extension/local.rs::extend_via_local_homography` | candidate + K-nearest → attached | Per-candidate local homography, project + revalidate. | 📚 |
| Recovery schedule | `pg shared/recovery_schedule.rs::run_schedule` | labelled + params → recovered (fixed point) | Iterate extend→fill→validate→drop until stable. Opt-in via `RecoverySchedule`. | 📚 |

## 8. Validation & wrong-label filters

The precision firewall: every check here is *drop-only* (a corner is removed, never
relabelled), upholding the "no false positives" contract.

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Validation pipeline | `pg shared/validate/mod.rs::validate` | labelled + params → rejections | Compose the checks below into one pass. | ✅ |
| Line collinearity | `pg shared/validate/lines.rs::line_collinearity_flags` | labelled → rejected idx | Flag 3-point grid-line sets failing collinearity. | ✅ |
| Per-corner local-H residual | `pg shared/validate/local_h.rs::local_h_residual` | labelled → rejected idx | Fit local H from K nearest, reject high relative residual. | ✅ |
| Wrong-label edge drops | `pg shared/validate/wrong_label_filters/mod.rs::topological_wrong_label_drops` | labelled + params → dropped | Drop overlong / off-axis / duplicate-pixel edges. | ✅ |
| Lattice-orientation parity | `pg shared/validate/wrong_label_filters/mod.rs::lattice_orientation_drops` | labelled → dropped | `sign(e_u × e_v)` is constant under a homography; drop minority-sign labels. Invariant, no tolerance. | ✅ |
| Frontier-kink smoothness | `pg shared/validate/wrong_label_filters/mod.rs::frontier_curvature_drops` | labelled + lines → dropped | Second-order line-spacing kink past the true boundary. | ✅ |
| Largest-component filter | `pg shared/validate/wrong_label_filters/mod.rs::largest_component_filter` | labelled → subset | Keep only the largest cardinally-connected component. | ✅ |
| Chessboard geometry check | `chess pipeline/geometry_check.rs::run_geometry_check` | labelled → validated | Sequence the pg validators on the chess output. | ✅ |
| Output normalize / rebase | `chess pipeline/output.rs::build_detection` + `pg expert.rs::lattice::normalize_square_entries` | labelled → `ChessboardDetection` | Rebase to non-negative, canonicalise image-axis orientation. | ✅ |
| Post-build consistency check | `pg check/mod.rs::check_consistency` | solution → report | Standalone post-detection validation (public task). | 📚 |

## 9. Marker decode (ArUco)

The codec layer: no quad/grid detection of its own — it decodes within a grid it is
handed. `aruco/src/scan/` is one cohesive scanner (`mod.rs` decodes, `sample.rs` samples cells).

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Dictionary lookup | `aruco dictionary.rs` | dict id → code + metadata | Embedded ArUco/AprilTag code tables. | ✅ |
| Cell warp + bit sample | `aruco scan/sample.rs::sample_cell` | cell quad + image → grid samples | Homography-warp the cell, take the mean over each printed bit. | ✅ |
| Otsu threshold (+ multi-threshold) | `aruco threshold.rs` | samples → binary bits | Otsu binarisation with multi-threshold fallback. | ✅ |
| Hamming match | `aruco matcher.rs::match_code` | observed code → (id, rotation, hamming) | Brute-force XOR+popcount over all 4 rotations of all codes. | ✅ |
| Border score + detection build | `aruco scan/mod.rs::build_detection` | samples + match → `MarkerDetection` | Border-ring confidence + assemble typed detection. | ✅ |

## 10. ChArUco matching & corner ID

Grid is delegated to `chess`; markers are decoded by `aruco`. This crate owns the
*alignment* (which marker sits where) and corner-ID assignment. **The board-level
soft-LL matcher is the sole matcher** (`charuco detector/board_match/`); markers
are re-emitted under the chosen hypothesis, so a returned marker can never disagree
with its alignment. Deep dive:
[ChArUco alignment & corner IDs](../../book/src/algo_charuco_alignment.md).

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Board-level hypothesis matcher (soft-LL) | `charuco detector/board_match/diagnostics.rs::match_board_diag` | cells + image → markers + alignment | Dense (cell×id×rotation) soft-bit log-likelihood; enumerate D4×translation; pick max-score with chance gate (Chernoff bound against random codes) and margin gate; re-emit markers under the chosen hypothesis. | ✅ **sole matcher** |
| Marker-cell enumeration | `charuco detector/marker_sampling.rs::build_marker_cells` | corner map → 4-corner cells | Enumerate complete grid squares to decode. | ✅ |
| Grid smoothing (opt) | `charuco detector/grid_smoothness.rs::smooth_grid_corners` | corners + image → refined | Per-corner ChESS re-detect to tighten the grid. | ✅ |
| Corner-ID assignment | `charuco detector/corner_mapping.rs::map_charuco_corners` | corners + alignment → `CharucoCorner`s | Map grid→board coords, look up charuco id, dedup per cell. | ✅ |
| Homography corner refit | `charuco detector/corner_refit.rs::validate_and_fix_corners` | corners + inlier markers → refined | Global board→image H; flag deviating corners, re-detect via a ChESS ROI (the front end's localizer) sized by the locally predicted pitch; a re-detection must pass the same deviation test, one claimant per corner. | ✅ |
| Multi-component merge | `charuco detector/merge.rs::merge_charuco_results` | per-component results → union | Dedup + union across grid components. | ✅ |

## 11. PuzzleBoard decode

Grid delegated to `chess`; everything below is local. Master pattern is 501×501
(= 3×167 cyclic periods). Deep dive:
[`algorithms/puzzle_detection_spec.md`](../algorithms/puzzle_detection_spec.md).

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Edge-bit sampling | `puzzle detector/edge_sampling.rs` | image + edge endpoints + refs → (bit, confidence) | Sample intensity at the edge midpoint, classify vs bright/dark refs. | ✅ |
| Cell reference estimation | `puzzle detector/edge_sampling.rs` | image + adjacent cells → (bright, dark) | Local bright/dark levels for bit classification. | ✅ |
| CRT master row/col | `puzzle detector/decode/mod.rs::crt_master_row` / `crt_master_col` | cyclic residues (mod 3, mod 167) → master coord [0,501) | Chinese-Remainder recovery of absolute master index. | ✅ |
| Hard-weighted decode | `puzzle detector/decode/hard.rs::decode` | observed edges + max-BER → outcome | Precompute H/V contribution tables, scan master origins, rank by (matched, weighted score). | ✅ |
| Soft-LL decode | `puzzle detector/decode/soft.rs::decode_soft` | edges + soft config → outcome | Per-bit log-likelihood scan with best-vs-runner-up margin gate. | ✅ |
| Master-origin scan (CRT collapse) | `puzzle detector/decode/hard.rs` | contribution tables → best origin | O(8·501) origin walk via CRT collapse. | ✅ |
| Master-ID encode + wrap | `puzzle detector/pipeline/mod.rs::master_ij_to_id` / `wrap_master` | (i,j)+transform+origin → flat id | Flat id = `j·501+i`; preserves `target_position` invariant. | ✅ |
| Component decode ranking | `puzzle detector/pipeline/mod.rs::is_better_component_decode` | two decodes → better | Lexicographic: edges matched, BER, then margin/confidence. | ✅ |

## 12. PuzzlePole cyclic decode

The PuzzleBoard pattern wrapped on a cylinder. Grid and edge sampling are §11's
verbatim; what differs is *where the code lives*. A seamless wrap makes the
master repeat exactly two piece rows, and the decode window spans more than
three — so a seam-crossing window matches **no** master position, and a pole is
decoded against its own `p`-periodic code stripe rather than the 501×501 master.
Deep dive: [`algorithms/puzzlepole_construction.md`](../algorithms/puzzlepole_construction.md).

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Seamless-period derivation | `puzzle pole/periods.rs::is_seamless` | (period, start row) → bool | Whether a whole piece row — both edge families and the checkerboard parity, over all 501 columns — repeats at `s` and `s+1`. Re-derives the paper's table from the shipped maps. | ✅ |
| Cyclic code stripe | `puzzle pole/code.rs::PoleCode::new` | period → `p` horizontal-bit patterns | The wrapped strip's own code, keyed by `master_row mod p` so the scorer and `map_a`'s mod-3 index agree on one number. | ✅ |
| Cyclic origin enumeration | `puzzle detector/decode/fixed.rs::decode_fixed_hard` / `decode_fixed_soft` over `BoardRect::pole` | observed edges + `AxisExtent::Cyclic` → outcome | Direct enumeration over a ring of `p` origins × the clamped axial window. Cannot use §11's CRT collapse: that needs `gcd(3, 167) = 1`, and a pole's row moduli are 3 and `p` with `3 \| p`. | ✅ |
| Pole coordinate + object point | `puzzle pole/geometry.rs::object_position` | (axial, cyclic) + spec → `Point3` | Seam-relative angle `2πk/p` lifted onto the cylinder; the 3-D half of a 2D↔3D correspondence. | ✅ |
| Post-decode window floor | `puzzle pole/pipeline.rs` | decoded rect + config → accept/refuse | Rectangular span floor applied *after* the decode fixes which local axis is which — nothing beforehand can tell a 5×8 fragment lying one way from the same fragment lying the other. | ✅ |
| Injectivity guard | `puzzle pole/pipeline.rs` | labelled corners → accept/refuse | A pole cannot show one corner twice, so a repeated id is refused rather than reported. | ✅ |

## 13. Circle-marker detection (marker board)

Grid delegated to `chess`; circles are the pose anchor, not decoded markers.

| Algorithm | Home | In → Out | Computes | Status |
|---|---|---|---|---|
| Circle scoring | `marker circle_score.rs::DiskProbe::score` | warped cell + params → (center, contrast, polarity, squareness) | Disk-vs-ring level contrast, then a shape gate: the 4-theta harmonic of a probe ladder, minus the 2-theta one an ellipse would explain, must stay near zero. | ✅ |
| Circle detection via warp | `marker detect.rs::detect_circles_via_square_warp` | image + corner map → candidates | Warp each cell, score circles, rank by polarity. | ✅ |
| Board-frame resolution | `marker match_circles.rs::resolve_board_frame` | expected + candidates → alignment + matches | Hypothesis-and-verify over `C4`: enumerate every seeded `(rotation, translation)`, score by circles explained exactly, accept only a unique full-layout frame. | ✅ |

---

## Algorithm × pipeline matrix

Rows = atomic algorithms (collapsed to families); columns = the five shipping
detectors plus the standalone grid library. `●` = on this pipeline's production
path; `○` = available to it but not default; blank = unused by it.

| Algorithm family | Chess | ChArUco | Puzzle | Pole | Marker | Grid-lib (pg public API) |
|---|:--:|:--:|:--:|:--:|:--:|:--:|
| Homography / projective fit (§1) | ● | ● | ●¹ | ●¹ | ● | ● |
| Image warp + curvature predict (§1) | ● | ● | ● | ● | ● | |
| ChESS prefilter + axis cache (§2) | ● | ●² | ●² | ●² | ●² | |
| Axis clustering (§3) | ● | ●² | ●² | ●² | ●² | ● |
| Topological **square** assembly (§4) | ● | ●² | ●² | ●² | ●² | ● |
| Topological **hex** assembly (§4) | | | | | | ● 📚 |
| Orientation synthesis (§5) | | | | | | ● 📚 |
| Component merge — geometric (§6) | ● | ●² | ●² | ●² | ●² | ● |
| Component merge — shared-index (§6) | ● | ●² | ●² | ●² | ●² | |
| Grow + interior fill (§7) | ● | ●² | ●² | ●² | ●² | ● |
| Local-H extension + recovery schedule (§7) | | | | | | ● 📚 |
| Validation + wrong-label drops (§8) | ● | ●² | ●² | ●² | ●² | ● |
| ArUco decode (§9) | | ● | | | | |
| ChArUco board-level matcher (§10) | | ● | | | | |
| ChArUco corner-id + refit + linkage (§10) | | ● | | | | |
| PuzzleBoard edge decode + CRT (§11) | | | ● | ●³ | | |
| PuzzlePole cyclic decode (§12) | | | | ● | | |
| Circle scoring + matching (§13) | | | | | ● | |

¹ Puzzle and Pole reach §1 only transitively through their embedded chess
detector.
² ChArUco / Puzzle / Pole / Marker reach §2–§8 **through** their embedded `chess`
detector, not by calling `pg` directly — `chess` is the only detector crate
that depends on `projective-grid` (see [`dependency-and-layering.md`](dependency-and-layering.md)).
³ The pole shares §11's edge sampling and period-3 consensus, but not its origin
recovery: the CRT collapse needs coprime row moduli and a pole's are 3 and `p`
with `3 | p`, so it enumerates a ring instead (§12).

### The one-paragraph takeaway

Every shipping detector funnels through **one** grid path: ChESS corners →
axis-cluster → **topological square** assembly → geometric merge → grow/fill →
validate. The marker family (`charuco`, `puzzle`, `pole`, `marker`) then bolts a *decode*
stage on top (§9–§13); the pole reuses §11 wholesale and replaces only the origin
recovery. The surrounding per-family detection skeleton is copied rather than
shared ([backlog B-13](../development/backlog.md#b-13)). The breadth lives in
`pg`'s `📚` rows (hex, orientation-free, recovery schedule) — intended library
surface, exercised by no detector here.
