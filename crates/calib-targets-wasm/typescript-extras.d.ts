// TypeScript object-shape declarations for `@vitavision/calib-targets`.
//
// The auto-generated `calib_targets_wasm.d.ts` (above) types only the
// function signatures. This block describes the JSON-serialised shapes
// of every parameter and result type that crosses the WASM boundary.
//
// Names and field layouts mirror the Rust serde structs verbatim; renaming
// any Rust field requires an update here. Public enums on the Rust side
// are `#[non_exhaustive]`, so consumer match statements should default
// to a `_:` arm.

// ---------------------------------------------------------------------------
// Printable-target generation
// ---------------------------------------------------------------------------

/** Display geometry for a native-resolution grayscale calibration PNG. */
export interface ScreenTargetOptions {
  width_px: number;
  height_px: number;
  pixel_pitch_mm: number;
  /** Minimum white margin in pixels, default 1. */
  margin_px?: number;
}

export type ScreenTargetSpec = Extract<
  PrintableTargetSpec,
  { kind: "chessboard" | "charuco" | "puzzle_board" }
>;

/** The saved JSON sidecar for a native-resolution screen PNG. */
export interface ScreenTargetMetadata {
  screen: ScreenTargetOptions;
  board_origin_px: [number, number];
  requested_square_size_mm: number;
  square_size_px: number;
  /** Realized target geometry. Use its square size for calibration. */
  target: ScreenTargetSpec;
}

/** Output of `render_screen_target`. */
export interface ScreenTargetBundle {
  png_bytes: Uint8Array<ArrayBuffer>;
  json_text: string;
}

/**
 * A printable-target document — the input to `render_target_bundle_json`,
 * mirroring Rust `calib_targets_print::PrintableTargetDocument`.
 *
 * This is the same JSON the CLI reads and `testdata/printable/*.json` holds,
 * so a document authored against this type is portable between the CLI, the
 * Rust API and the browser. `page` and `render` are optional: omitting them
 * yields A4 portrait with 10 mm margins at 300 DPI.
 *
 * Prefer this over the fixed-arity `render_*_bundle` helpers whenever page
 * size, orientation, margin, or a spec field the helpers do not name (e.g.
 * ChArUco `border_bits`, marker-board circle placement) matters.
 */
export interface PrintableTargetDocument {
  /** JSON schema version. Currently `1`; defaults to `1` when omitted. */
  schema_version?: number;
  /** The target geometry to render. */
  target: PrintableTargetSpec;
  /** Page the target is placed on. Defaults to A4 portrait, 10 mm margins. */
  page?: PageSpec;
  /** Rendering options. Defaults to 300 DPI without debug annotations. */
  render?: RenderOptions;
}

/**
 * Union of printable target geometries — Rust `TargetSpec`, internally tagged
 * on `kind`. The Rust enum is `#[non_exhaustive]`; default any `switch` on
 * `kind`.
 */
export type PrintableTargetSpec =
  | {
      kind: "chessboard";
      /** Inner-corner counts, each >= 2. */
      inner_rows: number;
      inner_cols: number;
      square_size_mm: number;
      /**
       * White inset square drawn centred inside every black square, as a
       * fraction of the square side, in `[0, 1)`. Absent or `0` means no
       * inset — the two are equivalent, since callers of this API always
       * send an explicit number with `0` meaning "off". Never moves a
       * corner intersection.
       */
      inner_square_rel?: number;
    }
  | {
      kind: "charuco";
      /** Square counts, each >= 2 (not inner corners). */
      rows: number;
      cols: number;
      square_size_mm: number;
      /** Marker side relative to the square, in (0, 1]. */
      marker_size_rel: number;
      /** Dictionary name from `list_aruco_dictionaries()`. */
      dictionary: string;
      /** Defaults to `"opencv_charuco"`. */
      marker_layout?: MarkerLayout;
      /** Marker border width in cells. Defaults to 1. */
      border_bits?: number;
      /**
       * White inset square drawn centred inside every plain black checker
       * square, as a fraction of the square side, in `[0, 1)`. Absent or
       * `0` means no inset. Never applied to an ArUco marker's bit cells,
       * and never moves a corner intersection.
       */
      inner_square_rel?: number;
    }
  | {
      kind: "marker_board";
      inner_rows: number;
      inner_cols: number;
      square_size_mm: number;
      /** Exactly three circles — Rust `[MarkerCircleSpec; 3]`. */
      circles: [
        PrintableMarkerCircleSpec,
        PrintableMarkerCircleSpec,
        PrintableMarkerCircleSpec,
      ];
      circle_diameter_rel: number;
      /**
       * White inset square drawn centred inside every black checkerboard
       * square, as a fraction of the square side, in `[0, 1)`. Absent or
       * `0` means no inset. Never moves a corner intersection.
       */
      inner_square_rel?: number;
    }
  | {
      kind: "puzzle_board";
      rows: number;
      cols: number;
      square_size_mm: number;
      /** Offset into the 501x501 master pattern. Both default to 0. */
      origin_row?: number;
      origin_col?: number;
      /** Edge-dot diameter as a fraction of the square side. Defaults to 1/3. */
      dot_diameter_rel?: number;
    }
  | {
      kind: "puzzlepole";
      /**
       * Pieces around the circumference. Only a few values close seamlessly —
       * call `puzzlepole_periods()` for the supported ones. The cylinder
       * diameter is `circumference_squares * square_size_mm / PI` and is not
       * otherwise adjustable.
       */
      circumference_squares: number;
      /** Master row the strip is cut from — the seam. */
      start_row: number;
      /** Pieces along the cylinder axis. */
      axial_squares: number;
      square_size_mm: number;
      /**
       * Master column the strip is cut from. Strips cut from disjoint column
       * windows share no corner, which is how several poles are told apart.
       * Defaults to 0.
       */
      axial_start_col?: number;
      /** Edge-dot diameter as a fraction of the piece side. Defaults to 1/3. */
      dot_diameter_rel?: number;
    };

/**
 * One circular marker in a *printable* marker board — Rust
 * `calib_targets_print::MarkerCircleSpec`.
 *
 * Distinct from {@link MarkerCircleSpec}, the detector's spec, which addresses
 * the same circle as a `cell` rather than as `i`/`j`. The two Rust types share
 * a name across two crates; this module has one flat namespace, and two
 * same-named `interface` declarations here would silently *merge* into one
 * requiring the fields of both — leaving neither constructible.
 */
export interface PrintableMarkerCircleSpec {
  /** Cell column (increases right). */
  i: number;
  /** Cell row (increases down). */
  j: number;
  polarity: CirclePolarity;
}

/** Page size — Rust `PageSize`, internally tagged on `kind`. */
export type PageSize =
  | { kind: "a4" }
  | { kind: "letter" }
  | { kind: "custom"; width_mm: number; height_mm: number };

/** Page geometry the target is centred on — Rust `PageSpec`. */
export interface PageSpec {
  size: PageSize;
  orientation: "portrait" | "landscape";
  margin_mm: number;
}

/** Rendering options — Rust `RenderOptions`. */
export interface RenderOptions {
  debug_annotations: boolean;
  png_dpi: number;
}

/**
 * Full output of `render_*_bundle` — mirrors Rust
 * `calib_targets_print::GeneratedTargetBundle`.
 *
 * `png_bytes` is materialised as a `Uint8Array` so binary data crosses
 * the WASM boundary as a typed array (single-buffer copy) rather than as
 * a generic JS array of integers.
 *
 * The Rust struct is `#[non_exhaustive]`; consumers should default any
 * future-format `switch` and avoid exhaustive destructuring.
 */
export interface GeneratedTargetBundle {
  /** The target description serialized as JSON. */
  json_text: string;
  /** The target rendered as an SVG document. */
  svg_text: string;
  /** The target rendered as PNG image bytes. */
  png_bytes: Uint8Array;
  /**
   * The target rendered as a DXF document — chrome-on-glass
   * photolithography handoff (`AC1015` ASCII, `$INSUNITS = 4` mm,
   * Y-up cartesian, single `PATTERN` layer carrying `Fill::Black`
   * regions only).
   */
  dxf_text: string;
}

// ---------------------------------------------------------------------------
// Geometry primitives
// ---------------------------------------------------------------------------

/** `nalgebra::Point2<f32>` serialises as a 2-tuple. */
export type Point2 = [number, number];

/** `nalgebra::Point3<f32>` serialises as a 3-tuple. */
export type Point3 = [number, number, number];

/** Canonical integer grid coordinate `(u, v)` (Rust `Coord`). `u` is the
 * grid's first axis (right), `v` the second (down). */
export interface Coord {
  u: number;
  v: number;
}

export interface GridTransform {
  lattice: "square" | "hex";
  /** Row-major integer matrix applied before translation. */
  matrix: [[number, number], [number, number]];
  /** Integer translation `[tx, ty]` in grid units. */
  translation: [number, number];
}

/** Semantic alias: detector alignment uses the canonical affine transform. */
export type GridAlignment = GridTransform;

// ---------------------------------------------------------------------------
// Corner outputs
// ---------------------------------------------------------------------------

/**
 * One local grid axis of a corner: `angle` in radians (modulo π) and
 * `fit_std_error`, the standard error of the axis fit in radians — a
 * fit-quality score (lower is a cleaner fit; `π` means no information), not a
 * calibrated 1σ bound on the angle.
 */
export interface AxisEstimate {
  angle: number;
  fit_std_error: number;
}

/**
 * Covariance of a corner position in px², image frame: the symmetric matrix
 * `[[xx, xy], [xy, yy]]` (Rust `PositionCovariance`).
 */
export interface PositionCovariance {
  xx: number;
  xy: number;
  yy: number;
}

/**
 * How well a detection's corners are localized (Rust `DetectionQuality`),
 * measured on the corners it delivered.
 *
 * The local check predicts every corner with at least six of its eight grid
 * neighbours from those neighbours alone (the intersection of the lines
 * through its opposite neighbours, the corner left out)
 * and whitens the residual with the corner's and the prediction's covariance.
 * `variance_factor` ≈ 1: the covariances describe the local scatter; < 1:
 * conservative; > 1: overconfident or an unmodelled effect (expected on real
 * images). A frame-comparable number, not a pass/fail test.
 *
 * Every field but the two `local_residual_*` comes from the covariance and is
 * deprecated with {@link ChessConfig.uncertainty}.
 */
export interface DetectionQuality {
  /**
   * Image noise (gray levels, 1σ) the covariances were computed with; `null`
   * when no corner carries a covariance (uncertainty off, the default), the
   * detector did not run the corner pass itself (`*_with_corners`), or the
   * noise estimate declined.
   */
  noise_sigma: number | null;
  /** Fraction of delivered corners carrying a covariance, in `[0, 1]`. */
  covariance_coverage: number;
  /** Median per-corner σ along the least certain direction, px. */
  median_sigma_px: number | null;
  /** 95th-percentile (nearest rank) per-corner σ, px. */
  p95_sigma_px: number | null;
  /** Corners with a complete enough neighbourhood for the local check. */
  local_residual_count: number;
  /** RMS leave-one-out residual length over those corners, px. */
  local_residual_rms_px: number | null;
  /** Corners in `variance_factor` (every covariance it needs present). */
  variance_factor_count: number;
  /** Robust variance factor σ̂₀² (`median(z) / ln 2`) of the whitened residuals. */
  variance_factor: number | null;
}

export interface Corner {
  position: Point2;
  /**
   * Covariance of `position` in px², or `null` when none was measured.
   * Optional on input: a corner cloud built by hand may omit it.
   */
  position_covariance?: PositionCovariance | null;
  /** Two orthogonal grid axes (`axes[1] − axes[0] ≈ π/2`). */
  axes: [AxisEstimate, AxisEstimate];
  strength: number;
}

export type TargetKind =
  | "chessboard"
  | "charuco"
  | "checkerboard_marker"
  | "puzzle_board";

export interface LabeledCorner {
  position: Point2;
  /**
   * Covariance of `position` in px² (image frame), or `null` when the corner
   * detector measured none: uncertainty off (the default), an upscale stage
   * without an image refiner,
   * a noise estimate that declined (e.g. JPEG — supply a known noise level
   * in `uncertainty`).
   */
  position_covariance: PositionCovariance | null;
  /** Integer `(u, v)` grid label, rebased so the bounding-box minimum is `(0, 0)`. */
  grid: Coord | null;
  /** Logical target ID (ChArUco marker-referenced corner, PuzzleBoard master ID). */
  id: number | null;
  /** Physical position in mm on the printed board, when known. */
  target_position: Point2 | null;
  /** Detector-specific quality score (higher is better). */
  score: number;
}

export interface TargetDetection {
  kind: TargetKind;
  corners: LabeledCorner[];
}

// ---------------------------------------------------------------------------
// Detector-specific result types
// ---------------------------------------------------------------------------

/** A single labelled chessboard corner (Rust `ChessboardCorner`). */
export interface ChessboardCorner {
  /** Sub-pixel image position. */
  position: Point2;
  /**
   * Covariance of `position` in px² (image frame), or `null` when the corner
   * detector measured none: uncertainty off (the default), an upscale stage
   * without an image refiner,
   * a noise estimate that declined (e.g. JPEG — supply a known noise level
   * in `uncertainty`).
   */
  position_covariance: PositionCovariance | null;
  /** Grid label `(u, v)` — always present for a chessboard corner. */
  grid: Coord;
  /** Index into the input `corners` slice that produced this corner. */
  input_index: number;
  /** Corner score (higher is better). */
  score: number;
}

/** Result of chessboard detection (Rust `ChessboardDetection`). */
export interface ChessboardDetection {
  /** The labelled corners. */
  corners: ChessboardCorner[];
  /** Grid pitch in pixels; `null` only on results built without a seed. */
  cell_size: number | null;
  /** Localization quality of `corners`. */
  quality: DetectionQuality;
}

export interface MarkerDetection {
  id: number;
  gc: Coord;
  rotation: number;
  hamming: number;
  score: number;
  border_score: number;
  code: number;
  inverted: boolean;
  corners_rect: [Point2, Point2, Point2, Point2];
  corners_img: [Point2, Point2, Point2, Point2] | null;
}

export interface CharucoCorner {
  position: Point2;
  /**
   * Covariance of `position` in px² (image frame), or `null` when the corner
   * detector measured none: uncertainty off (the default), an upscale stage
   * without an image refiner,
   * a noise estimate that declined (e.g. JPEG — supply a known noise level
   * in `uncertainty`).
   */
  position_covariance: PositionCovariance | null;
  grid: Coord;
  id: number;
  target_position: Point2;
  score: number;
}

export interface CharucoDetection {
  corners: CharucoCorner[];
  /** Markers consistent with `alignment` (inliers of the chosen hypothesis). */
  markers: MarkerDetection[];
  alignment: GridAlignment;
  /** Localization quality of `corners`. */
  quality: DetectionQuality;
}

export interface MarkerBoardCorner {
  position: Point2;
  /**
   * Covariance of `position` in px² (image frame), or `null` when the corner
   * detector measured none: uncertainty off (the default), an upscale stage
   * without an image refiner,
   * a noise estimate that declined (e.g. JPEG — supply a known noise level
   * in `uncertainty`).
   */
  position_covariance: PositionCovariance | null;
  grid: Coord;
  id: number | null;
  target_position: Point2 | null;
  score: number;
}

export interface MarkerBoardDetection {
  corners: MarkerBoardCorner[];
  alignment: GridAlignment | null;
  /** Localization quality of `corners`. */
  quality: DetectionQuality;
}

/**
 * Compact decode quality summary (Rust `PuzzleBoardDecodeInfo`).
 *
 * Winner-vs-runner-up scoring evidence and the raw per-edge observations
 * live in the `PuzzleBoardDiagnostics` payload returned by
 * `diagnose_puzzleboard`.
 */
export interface PuzzleBoardDecodeInfo {
  /** Total observed edges that contributed to the decode. */
  edges_observed: number;
  /** Observed edges whose bit matched the master after alignment. */
  edges_matched: number;
  /** Mean confidence across contributing edges. */
  mean_confidence: number;
  /** Hamming error rate across all observed bits after alignment. */
  bit_error_rate: number;
  /**
   * Distinct master bits the fragment reads. Both code maps repeat every three
   * rows or columns, so this is `~6w` against `~2w²` sampled dots;
   * `edges_observed / logical_bits` is the redundancy available.
   */
  logical_bits: number;
  /**
   * Hamming error rate over `logical_bits`, after the period-3 replicas have
   * been majority-voted. This is the rate the error budget gates on.
   */
  logical_bit_error_rate: number;
  /**
   * Fraction of confidence mass that lost its period-3 class vote — a
   * read-quality meter computed before any pose hypothesis, so it is meaningful
   * even when the decode is wrong. Near zero on a clean board.
   */
  dot_dissent_rate: number;
  /** Absolute master-board origin of local `(0, 0)`. */
  master_origin_row: number;
  /** Absolute master-board origin of local `(0, 0)`. */
  master_origin_col: number;
}

export interface PuzzleBoardCorner {
  position: Point2;
  /**
   * Covariance of `position` in px² (image frame), or `null` when the corner
   * detector measured none: uncertainty off (the default), an upscale stage
   * without an image refiner,
   * a noise estimate that declined (e.g. JPEG — supply a known noise level
   * in `uncertainty`).
   */
  position_covariance: PositionCovariance | null;
  grid: Coord;
  id: number;
  target_position: Point2;
  score: number;
}

export interface PuzzleBoardDetection {
  corners: PuzzleBoardCorner[];
  alignment: GridAlignment;
  decode: PuzzleBoardDecodeInfo;
  /** Localization quality of `corners`. */
  quality: DetectionQuality;
}

// ---------------------------------------------------------------------------
// Parameters: ChESS corners
// ---------------------------------------------------------------------------

/**
 * @deprecated chess-corners 3.0 keeps `"canonical"` only. For blurred boards
 * lower {@link ChessConfig.threshold} instead.
 */
export type ChessRing = "canonical" | "broad";
export type OrientationMethod = "ring_fit" | "disk_fit";

/**
 * The image noise level a propagated covariance is expressed with:
 * `"estimate"` (from each image; unreliable on demosaiced or JPEG input) or
 * `{ known: σ }`, the image's total pixel noise in gray levels (`>= 0`).
 *
 * @deprecated It serves only {@link Uncertainty}.
 */
export type NoiseLevel = "estimate" | { known: number };

/**
 * Which position uncertainty each corner reports. `"off"` (the default)
 * reports no position covariance and makes no noise estimate;
 * `{ propagated: { noise } }` propagates the image noise through each corner's
 * localizer and adds a per-localizer systematic term. Corner positions are
 * identical under both.
 *
 * @deprecated The covariance does not tell accurate corners from inaccurate
 * ones, and chess-corners 3.0 removes it. To weight corners, use one constant
 * for all of them.
 */
export type Uncertainty = "off" | { propagated: { noise: NoiseLevel } };

/** The ChESS detector's own localizer: center of mass of the response map. */
export interface CenterOfMassConfig {
  /** @deprecated chess-corners 3.0 fixes it at 2. */
  radius: number;
}

/** Quadratic saddle-surface fit on the image patch. */
export interface SaddlePointConfig {
  radius: number;
  /** @deprecated chess-corners 3.0 fixes it at 0.001. */
  det_margin: number;
  /** @deprecated chess-corners 3.0 fixes it at 1.5. */
  max_offset: number;
  /** @deprecated chess-corners 3.0 fixes it at 0.0001. */
  min_abs_det: number;
}

/**
 * The optional image-refinement stage ({@link ChessConfig.refiner}), an
 * externally tagged union exactly as Rust's `chess_corners::ImageRefiner`
 * serialises, e.g.
 * `{ saddle_point: { radius: 2, det_margin: 1e-3, max_offset: 1.5, min_abs_det: 1e-4 } }`.
 * That one is the workspace default. On ChESS it replaces the center of mass
 * and starts from the integer response peak; a corner it rejects follows
 * {@link ChessStrategyConfig.on_refiner_reject}.
 */
export type ImageRefiner = { saddle_point: SaddlePointConfig };

/**
 * Pre-pipeline integer upscaling: `"disabled"`, or `{ fixed: k }` with
 * `k` in `{2, 3, 4}`.
 */
export type UpscaleConfig = "disabled" | { fixed: number };

export type MultiscaleConfig =
  | "single_scale"
  | {
      pyramid: {
        /** @deprecated chess-corners 3.0 fixes it at 2, the value to set now. */
        levels: number;
        /** @deprecated chess-corners 3.0 fixes it at 128. */
        min_size: number;
        /** @deprecated chess-corners 3.0 fixes it at 3. */
        refinement_radius: number;
      };
    };

/**
 * What a ChESS detection does with a corner the image refiner rejects:
 * `"keep_center_of_mass"` (the workspace default) keeps it at the ChESS
 * center-of-mass position, `"drop"` drops it. Ignored without an image
 * refiner.
 */
export type OnRefinerReject = "drop" | "keep_center_of_mass";

/** Strategy payload nested under {@link ChessConfig.strategy}. */
export interface ChessStrategyConfig {
  /** @deprecated See {@link ChessRing}. */
  ring: ChessRing;
  /** @deprecated See {@link CenterOfMassConfig}. */
  center_of_mass: CenterOfMassConfig;
  /** Omitted means `"drop"`, the `chess-corners` default. */
  on_refiner_reject?: OnRefinerReject;
}

/**
 * 3-point subpixel fit of the Radon response-map peak.
 *
 * @deprecated See {@link RadonConfig}.
 */
export type PeakFitMode = "parabolic" | "gaussian";

/**
 * Whole-image Radon detector payload nested under {@link ChessConfig.strategy}.
 *
 * @deprecated chess-corners 3.0 removes the Radon detector. Use the `chess`
 * strategy, with `upscale: { fixed: 2 }` for small squares.
 */
export interface RadonConfig {
  ray_radius: number;
  image_upsample: number;
  response_blur_radius: number;
  peak_fit: PeakFitMode;
}

export type DetectionStrategy = { chess: ChessStrategyConfig } | { radon: RadonConfig };

/**
 * Shared NMS / peak-clustering thresholds, honoured by every strategy.
 *
 * @deprecated chess-corners 3.0 fixes both at 2.
 */
export interface DetectionParams {
  nms_radius: number;
  min_cluster_size: number;
}

/**
 * Mirrors the Rust `chess_corners::DetectorConfig` serde shape 1:1 — this is
 * the exact JSON the WASM entry points accept.
 */
export interface ChessConfig {
  strategy: DetectionStrategy;
  /**
   * Acceptance threshold. The ChESS strategy reads it as an absolute floor on
   * the raw response; Radon reads it as a fraction of the per-frame maximum.
   * A plain number since chess-corners 1.0 — there is no longer a tagged
   * `{ absolute } | { relative }` form, and ChESS has no relative mode.
   */
  threshold: number;
  /** @deprecated See {@link DetectionParams}. */
  detection: DetectionParams;
  multiscale: MultiscaleConfig;
  upscale: UpscaleConfig;
  /** `null` skips the per-corner axis fit; descriptors then carry no axes. */
  orientation_method: OrientationMethod | null;
  /** @deprecated chess-corners 3.0 fixes it at 3. */
  merge_radius: number;
  /**
   * Image-refinement stage, or `null` / omitted to keep the detector's own
   * localizer (ChESS center of mass, Radon peak fit). `default_chess_config()`
   * sets the saddle-point refiner.
   */
  refiner?: ImageRefiner | null;
  /**
   * Which position uncertainty each corner reports. Default `"off"`.
   *
   * @deprecated See {@link Uncertainty}.
   */
  uncertainty?: Uncertainty;
}

// ---------------------------------------------------------------------------
// Parameters: chessboard detector
//
// The Rust `ChessboardParams` carries a small stable core plus an opt-in,
// unstable `ChessboardAdvancedTuning` sub-struct. `advanced` is `Option`-wrapped and
// serialized as a NESTED `"advanced"` object (it is NOT flattened). When
// omitted, detection runs on the default tuning. The three stable keys
// (`min_labeled_corners`, `max_components`, `min_corner_strength`) are covered
// by semver; the `ChessboardAdvancedTuning` knobs are NOT and may change between minor
// versions. The Rust `ChessboardParams` uses `#[serde(deny_unknown_fields)]`, so
// any key outside the stable core / nested `advanced` block is rejected.
// ---------------------------------------------------------------------------

/** Global grid-direction centers for the topological pre-Delaunay gate. */
export interface AxisClusterCenters {
  /** First grid-axis direction (radians, `[0, π)`, `theta0 < theta1`). */
  theta0: number;
  /** Second grid-axis direction (radians, `[0, π)`, `theta0 < theta1`). */
  theta1: number;
}

/** Tuning knobs for the topological grid-build path (Rust `TopologicalParams`). */
export interface TopologicalParams {
  axis_align_tol_rad: number;
  max_axis_sigma_rad: number;
  opposing_edge_ratio_max: number;
  min_corners_for_component: number;
  min_quads_per_component: number;
  axis_cluster_centers: AxisClusterCenters | null;
  cluster_axis_tol_rad: number;
  edge_length_min_rel: number;
  edge_length_max_rel: number;
}

/** Tuning knobs for the shared local-geometry component merger (Rust `LocalMergeParams`). */
export interface LocalMergeParams {
  position_tol_rel: number;
  cell_size_ratio_tol: number;
  min_overlap: number;
  max_components: number;
}

/**
 * Opt-in, **unstable** per-stage chessboard tuning knobs (Rust
 * `ChessboardAdvancedTuning`). Nested under {@link ChessboardParams.advanced}. These
 * knobs are NOT covered by semver and may be renamed, retyped, or removed
 * between minor versions — leave them unset unless a specific input fails.
 */
export interface ChessboardAdvancedTuning {
  topological: TopologicalParams;
  component_merge: LocalMergeParams;
  num_bins: number;
  max_iters_2means: number;
  cluster_tol_deg: number;
  cluster_sigma_k: number;
  peak_min_separation_deg: number;
  min_peak_weight_fraction: number;
  attach_search_rel: number;
  attach_axis_tol_deg: number;
  attach_ambiguity_factor: number;
  step_tol: number;
  edge_axis_tol_deg: number;
  enable_weak_cluster_rescue: boolean;
  weak_cluster_tol_deg: number;
  max_booster_iters: number;
  /** Enable the narrow L-support recovery for admitted corners with unusable axes. */
  enable_geometry_only_recovery: boolean;
  /** Geometry-only prediction/search tolerance relative to local cell size. */
  geometry_recovery_tol_rel: number;
  geometry_check_line_tol_rel: number;
  geometry_check_local_h_tol_rel: number;
  line_min_members: number;
  validate_step_aware: boolean;
  enable_final_edge_shape_check: boolean;
}

/**
 * Chessboard detector parameters — the serialized shape of the Rust
 * `ChessboardParams`. The three stable keys below are the semver-covered core;
 * the optional `advanced` block holds the unstable per-stage tuning knobs and
 * is omitted from the wire format unless set.
 */
export interface ChessboardParams {
  // --- stable core ---
  min_labeled_corners: number;
  max_components: number;
  min_corner_strength: number;
  // --- opt-in, unstable tuning (omitted when unset) ---
  advanced?: ChessboardAdvancedTuning;
}

// ---------------------------------------------------------------------------
// Parameters: ChArUco
// ---------------------------------------------------------------------------

/**
 * Marker placement scheme — Rust `MarkerLayout`, which has exactly one variant.
 * The Rust enum is `#[non_exhaustive]`; default any `switch` on it.
 */
export type MarkerLayout = "opencv_charuco";

export interface CharucoBoardSpec {
  rows: number;
  cols: number;
  cell_size: number;
  marker_size_rel: number;
  /** Built-in dictionary name; see `list_aruco_dictionaries()`. */
  dictionary: string;
  /** Defaults to `"opencv_charuco"`. */
  marker_layout?: MarkerLayout;
  /**
   * Width, in marker cells, of the black ring printed around each marker
   * payload (OpenCV's `borderBits`). A property of the printed board; the
   * detector samples the ring it describes. Defaults to 1.
   */
  border_bits?: number;
}

/**
 * Opt-in, **unstable** ChArUco tuning knobs (Rust `CharucoAdvancedTuning`).
 * Nested under {@link CharucoParams.advanced}. These knobs govern the soft-bit
 * log-likelihood scoring and hypothesis-acceptance margin of the board-level
 * matcher, plus the grid-smoothness / marker-constrained corner-validation
 * gates and the secondary-component inlier floor. They are NOT covered by
 * semver and may be retuned, retyped, or removed between minor versions —
 * leave them unset unless tuning against a specific dataset with measured
 * evidence. Every field is optional: an omitted knob falls back to its Rust
 * default.
 */
export interface CharucoAdvancedTuning {
  /** Logistic slope κ for the soft-bit log-likelihood (larger = more confident per bit). */
  bit_likelihood_slope?: number;
  /** Clip floor applied to each per-bit log-likelihood term before summing across bits. */
  per_bit_floor?: number;
  /** Minimum margin `(best − runner-up) / (evidence the best placement's cells could carry)` required to accept a board hypothesis. */
  alignment_min_margin?: number;
  /** Border-black fraction below which a cell's weight is attenuated in the board score. */
  cell_weight_border_threshold?: number;
  /** Relative threshold for the local grid-smoothness pre-filter (× `px_per_square`). */
  grid_smoothness_threshold_rel?: number;
  /** Relative threshold for marker-constrained corner validation (× `px_per_square`). */
  corner_validation_threshold_rel?: number;
  /** Minimum marker inliers for secondary (non-largest) components. */
  min_secondary_marker_inliers?: number;
}

export interface CharucoParams {
  // --- stable core ---
  /**
   * ChESS corner front-end for the main detection pass.
   *
   * Defaults to the workspace default config. Set
   * `multiscale: { pyramid: … }` for coarse-to-fine detection on large
   * frames, or `upscale: { fixed: 2 }` for low-resolution boards whose
   * corners fall inside the ChESS ring margin. A `chess_cfg` argument passed
   * to a `detect_*` call overrides this field.
   */
  chess: ChessConfig;
  px_per_square: number;
  chessboard: ChessboardParams;
  board: CharucoBoardSpec;
  /**
   * Fraction of a marker bit cell ignored next to each cell edge, in
   * `[0, 0.5)`. Default `0.06`. The marker's size and border ring come from
   * `board`.
   */
  inset_frac?: number;
  min_marker_inliers: number;
  // --- opt-in, unstable tuning (omitted when unset) ---
  advanced?: CharucoAdvancedTuning;
}

// ---------------------------------------------------------------------------
// Parameters: marker board
// ---------------------------------------------------------------------------

export type CirclePolarity = "white" | "black";

export interface MarkerCircleSpec {
  cell: CellCoords;
  polarity: CirclePolarity;
}

/** Fixed marker-board layout (Rust `MarkerBoardSpec`). */
export interface MarkerBoardSpec {
  rows: number;
  cols: number;
  /** Optional square size in world units; enables `target_position` on corners. */
  cell_size?: number;
  circles: [MarkerCircleSpec, MarkerCircleSpec, MarkerCircleSpec];
  /**
   * Printed disk diameter as a fraction of the square side (default `0.5`).
   * Every radius the circle scorer probes is relative to this, so it is the
   * one place the disk size is stated.
   */
  circle_diameter_rel?: number;
}

export interface CircleScoreParams {
  patch_size: number;
  ring_thickness_frac: number;
  ring_radius_mul: number;
  min_contrast: number;
  samples: number;
  center_search_px: number;
}

export interface CircleMatchParams {
  max_candidates_per_polarity: number;
  /**
   * Expected circles that must agree on one board frame. Defaults to `3` —
   * the whole layout. The three circles exist only to break the board's
   * 4-fold rotational symmetry, and fewer than all three cannot do it.
   */
  min_offset_inliers: number;
}

export interface MarkerBoardParams {
  board: MarkerBoardSpec;
  /**
   * ChESS corner front-end for the main detection pass.
   *
   * Defaults to the workspace default config. Set
   * `multiscale: { pyramid: … }` for coarse-to-fine detection on large
   * frames, or `upscale: { fixed: 2 }` for low-resolution boards whose
   * corners fall inside the ChESS ring margin. A `chess_cfg` argument passed
   * to a `detect_*` call overrides this field.
   */
  chess: ChessConfig;

  chessboard: ChessboardParams;
  circle_score: CircleScoreParams;
  match_params: CircleMatchParams;
  /** Optional ROI in cell coords to restrict circle search: `[i0, j0, i1, j1]`. */
  roi_cells?: [number, number, number, number];
}

// ---------------------------------------------------------------------------
// Parameters: PuzzleBoard
// ---------------------------------------------------------------------------

export interface PuzzleBoardSpec {
  rows: number;
  cols: number;
  cell_size: number;
  origin_row: number;
  origin_col: number;
}

export type PuzzleBoardSearchMode =
  | { kind: "full" }
  | { kind: "fixed_board" };

export type PuzzleBoardScoringMode =
  | { kind: "hard_weighted" }
  | { kind: "soft_log_likelihood" };

export type PuzzleBoardSymmetryMode =
  | { kind: "rotations" }
  | { kind: "rotations_and_reflections" };

/**
 * Opt-in, **unstable** PuzzleBoard decode tuning knobs (Rust
 * `PuzzleBoardAdvancedTuning`). Nested under
 * {@link PuzzleBoardDecodeConfig.advanced}. All but `edge_consensus` are only
 * used under the `soft_log_likelihood` scoring mode. NOT covered by semver — leave unset
 * unless tuning against a specific dataset with measured evidence. Every field
 * is optional: an omitted knob falls back to its Rust default.
 */
export interface PuzzleBoardAdvancedTuning {
  /** Soft-LL logit slope: `logit = bit_likelihood_slope × confidence` at a clean match. */
  bit_likelihood_slope?: number;
  /** Lower bound applied to each per-bit `log_sigmoid` contribution. */
  per_bit_floor?: number;
  /** Minimum winner-vs-runner-up score gap required to accept a decode. */
  alignment_min_margin?: number;
  /**
   * Collapse the period-3 replicas to one entry per distinct master bit before
   * the accept/reject gates (both scoring modes). Default `true`.
   */
  edge_consensus?: boolean;
}

export interface PuzzleBoardDecodeConfig {
  min_window: number;
  min_bit_confidence: number;
  max_bit_error_rate: number;
  search_all_components: boolean;
  sample_radius_rel: number;
  search_mode: PuzzleBoardSearchMode;
  scoring_mode: PuzzleBoardScoringMode;
  symmetry_mode: PuzzleBoardSymmetryMode;
  // --- opt-in, unstable tuning (omitted when unset) ---
  advanced?: PuzzleBoardAdvancedTuning;
}

// ---------------------------------------------------------------------------
// PuzzlePole types and parameters
// ---------------------------------------------------------------------------

/** Specification of a physical PuzzlePole (Rust `PuzzlePoleSpec`). */
export interface PuzzlePoleSpec {
  circumference_squares: number;
  start_row: number;
  axial_start_col: number;
  axial_squares: number;
  cell_size_mm: number;
}

/** Decode knobs for a PuzzlePole (Rust `PuzzlePoleDecodeConfig`). */
export interface PuzzlePoleDecodeConfig {
  min_circumference_span?: number;
  min_axial_span?: number;
  min_bit_confidence?: number;
  max_bit_error_rate?: number;
  search_all_components?: boolean;
  sample_radius_rel?: number;
  scoring_mode?: PuzzleBoardScoringMode;
  symmetry_mode?: PuzzleBoardSymmetryMode;
  advanced?: PuzzleBoardAdvancedTuning;
}

/** Configuration for the PuzzlePole detector (Rust `PuzzlePoleParams`). */
export interface PuzzlePoleParams {
  chess?: ChessConfig;
  chessboard?: ChessboardParams;
  pole: PuzzlePoleSpec;
  decode?: PuzzlePoleDecodeConfig;
}

/** One decoded corner on a PuzzlePole (Rust `PuzzlePoleCorner`). */
export interface PuzzlePoleCorner {
  position: Point2;
  position_covariance?: PositionCovariance | null;
  grid: Coord;
  id: number;
  surface_position: Point2;
  object_position: Point3;
  score: number;
}

/** Result of detecting a PuzzlePole (Rust `PuzzlePoleDetection`). */
export interface PuzzlePoleDetection {
  corners: PuzzlePoleCorner[];
  alignment: GridAlignment;
  decode: PuzzleBoardDecodeInfo;
  spec: PuzzlePoleSpec;
  quality: DetectionQuality;
}

export interface PuzzleBoardParams {
  /**
   * ChESS corner front-end for the main detection pass.
   *
   * Defaults to the workspace default config. Set
   * `multiscale: { pyramid: … }` for coarse-to-fine detection on large
   * frames, or `upscale: { fixed: 2 }` for low-resolution boards whose
   * corners fall inside the ChESS ring margin. A `chess_cfg` argument passed
   * to a `detect_*` call overrides this field.
   */
  chess: ChessConfig;
  chessboard: ChessboardParams;
  board: PuzzleBoardSpec;
  decode: PuzzleBoardDecodeConfig;
}

// ---------------------------------------------------------------------------
// Diagnostics channel
//
// Returned by the `diagnose_*` / `diagnose_*_with_corners` functions as a
// `{ result, diagnostics }` object. The `diagnostics` payloads mirror the
// Rust diagnostics structs' `serde_json` shape and carry a LOOSER stability
// promise than the result types above — fields may be added or restructured
// between minor releases.
// ---------------------------------------------------------------------------

/** `{ result, diagnostics }` wrapper returned by `diagnose_*` / `diagnose_*_with_corners`. */
export interface DetectionWithDiagnostics<TResult, TDiagnostics> {
  /** The typed detection result, or `null` when detection failed. */
  result: TResult | null;
  /**
   * The diagnostics payload, produced even when detection fails
   * (best-effort evidence for overlays) — always present across ChArUco,
   * PuzzleBoard, PuzzlePole, and marker-board detectors.
   */
  diagnostics: TDiagnostics;
}

// --- ChArUco diagnostics (Rust `CharucoDetectDiagnostics`) -----------------

/** Best marker match found for a single cell (Rust `CellBestMatch`). */
export interface CellBestMatch {
  marker_id: number;
  rotation: number;
  score: number;
}

/** One scored board-placement hypothesis (Rust `DiagHypothesis`). */
export interface DiagHypothesis {
  rotation: number;
  /** `[Δcol, Δrow]` translation on the grid. */
  translation: [number, number];
  score: number;
  contributing_cells: number;
}

/** Reason the board matcher rejected a frame (Rust `RejectReason`). */
export type RejectReason =
  | { kind: "no_cells" }
  | { kind: "empty_board" }
  | { kind: "translation_window_empty" }
  | { kind: "evidence_at_chance"; evidence: number; chance_level: number }
  | { kind: "margin_below_gate"; margin: number; required: number }
  | { kind: "no_emitted_markers" };

/** Per-cell diagnostic record from the board matcher (Rust `CellDiag`). */
export interface CellDiag {
  gc: Coord;
  /** Four corners `[TL, TR, BR, BL]` in image pixels. */
  corners_img: [Point2, Point2, Point2, Point2];
  sampled: boolean;
  otsu: number;
  border_black: number;
  weight: number;
  mapped_bc?: [number, number];
  expected_id?: number;
  expected_score: number;
  best?: CellBestMatch;
  expected_bit_ll?: number[];
  interior_means: number[];
}

/** Board-level matcher diagnostics (Rust `BoardMatchDiagnostics`). */
export interface BoardMatchDiagnostics {
  cells: CellDiag[];
  chosen?: DiagHypothesis;
  runner_up?: DiagHypothesis;
  margin: number;
  total_hypotheses: number;
  rejection?: RejectReason;
  board_cols: number;
  board_rows: number;
  bits_per_side: number;
}

/** Final outcome of detecting one chessboard component (Rust `ComponentOutcome`). */
export type ComponentOutcome =
  | {
      status: "ok";
      markers: number;
      charuco_corners: number;
      raw_marker_count: number;
      raw_marker_wrong_id_count: number;
    }
  | { status: "failed"; reason: string };

/** Per-component ChArUco diagnostics (Rust `ComponentDiagnostics`). */
export interface ComponentDiagnostics {
  index: number;
  chess_corner_count: number;
  candidate_cell_count: number;
  board?: BoardMatchDiagnostics;
  outcome: ComponentOutcome;
}

/** ChArUco detector diagnostics payload (Rust `CharucoDetectDiagnostics`). */
export interface CharucoDetectDiagnostics {
  components: ComponentDiagnostics[];
  raw_marker_count: number;
  raw_marker_wrong_id_count: number;
}

// --- Marker-board diagnostics (Rust `MarkerBoardDiagnostics`) --------------

/** Integer cell coordinate, top-left corner indices (Rust `CellCoords`). */
export interface CellCoords {
  i: number;
  j: number;
}

/** Integer detected-to-board cell translation (Rust `CellOffset`). */
export interface CellOffset {
  di: number;
  dj: number;
}

/** A scored circle hypothesis (Rust `CircleCandidate`). */
export interface CircleCandidate {
  /** Circle center in image pixel coordinates. */
  center_img: Point2;
  cell: CellCoords;
  polarity: CirclePolarity;
  score: number;
  contrast: number;
  /**
   * 4-fold angular modulation not explained as an elliptical overtone, as a
   * fraction of `contrast`: `0` for a disk or a foreshortened disk,
   * `0.45..0.64` for the square an `inner_square_rel` inset draws.
   */
  squareness: number;
}

/** An expected-to-detected circle pairing (Rust `CircleMatch`). */
export interface CircleMatch {
  expected: MarkerCircleSpec;
  matched_index: number | null;
  offset_cells: CellOffset | null;
}

/** Marker-board detector diagnostics payload (Rust `MarkerBoardDiagnostics`). */
export interface MarkerBoardDiagnostics {
  /** Per-corner provenance back into the input ChESS-corner slice. */
  inliers: number[];
  /** Empty on the corners-only detection path. */
  circle_candidates: CircleCandidate[];
  /** Empty on the corners-only detection path. */
  circle_matches: CircleMatch[];
  /** Circles consistent with the best board frame, accepted or not. */
  alignment_inliers: number;
  /** Circles consistent with the best *competing* board frame. */
  alignment_runner_up_inliers: number;
  /** A second frame explained the circles as well, so no alignment was returned. */
  alignment_ambiguous: boolean;
}

// --- PuzzleBoard diagnostics (Rust `PuzzleBoardDiagnostics`) ---------------

/** Edge orientation in the local board frame (Rust `EdgeOrientation`). */
export type EdgeOrientation = "horizontal" | "vertical";

/** A raw per-edge bit observation sampled before alignment (Rust `PuzzleBoardObservedEdge`). */
export interface PuzzleBoardObservedEdge {
  /** Board row coordinate of the edge. */
  row: number;
  /** Board column coordinate of the edge. */
  col: number;
  orientation: EdgeOrientation;
  /** Observed bit (`0` / `1`). */
  bit: number;
  /** Per-bit confidence in `[0, 1]`. */
  confidence: number;
}

/** Winner-vs-runner-up decode scoring evidence (Rust `PuzzleBoardDecodeDiagnostics`). */
export interface PuzzleBoardDecodeDiagnostics {
  score_best?: number;
  score_runner_up?: number;
  score_margin?: number;
  runner_up_origin_row?: number;
  runner_up_origin_col?: number;
  runner_up_transform?: GridTransform;
  scoring_mode?: PuzzleBoardScoringMode;
}

/** PuzzleBoard detector diagnostics payload (Rust `PuzzleBoardDiagnostics`). */
export interface PuzzleBoardDiagnostics {
  /** Unfiltered raw per-edge bit observations sampled before alignment. */
  observed_edges: PuzzleBoardObservedEdge[];
  decode: PuzzleBoardDecodeDiagnostics;
}

// ===========================================================================
// Photometric / blur-aware corner refinement (calib-targets-core::blur)
// Matches schemas/board_photometric_options.json and serde_json payloads.
// ===========================================================================

/** Camera radiometric tone-response model (Rust `RadiometricModel`). */
export type RadiometricModel =
  | "linear"
  | "srgb"
  | { fixed_gamma: { gamma: number } }
  | { free_gamma: { initial_gamma: number } };

/** First-order spatial gradient of the blur covariance (Rust `BlurGradient`). */
export interface BlurGradient {
  /** ∂Σ/∂x as [∂Σxx/∂x, ∂Σxy/∂x, ∂Σyy/∂x], px²/px. */
  d_sigma_dx: [number, number, number];
  /** ∂Σ/∂y as [∂Σxx/∂y, ∂Σxy/∂y, ∂Σyy/∂y], px²/px. */
  d_sigma_dy: [number, number, number];
}

/** Physical display surface model (Rust `DisplaySurfaceModel`). */
export interface DisplaySurfaceModel {
  display_pixels_per_cell: number;
  mtf_sigma_display_px?: number;
  gray_levels?: number | null;
  rasterize_curved_features?: boolean;
}

/** Per-corner photometric fitting options (Rust `PhotometricFitOptions`). */
export interface PhotometricFitOptions {
  radiometric?: RadiometricModel;
  fit_ink_bleed?: boolean;
  use_varpro?: boolean;
  display?: DisplaySurfaceModel | null;
  known_blur_gradient?: BlurGradient | null;
}

/** Board-wide photometric corner refinement options (Rust `BoardPhotometricOptions`). */
export interface BoardPhotometricOptions {
  fit?: PhotometricFitOptions;
  puzzle_dot_diameter_rel?: number;
  two_pass_scatter_correction?: boolean;
}

/** Anisotropic 2-D Gaussian blur covariance Σ in image px² (Rust `BlurKernel`). */
export interface BlurKernel {
  xx: number;
  xy: number;
  yy: number;
}

/** Goodness-of-fit diagnostics for a photometric patch fit (Rust `BlurFitQuality`). */
export interface BlurFitQuality {
  window_cells: number;
  pixels: number;
  contrast: number;
  residual_rms: number;
  residual_autocorrelation: number;
}

/** Per-corner estimated blur kernel and uncertainty (Rust `CornerBlur`). */
export interface CornerBlur {
  sigma_px: number;
  sigma_std_error_px: number;
  kernel: BlurKernel;
  kernel_covariance: [
    [number, number, number],
    [number, number, number],
    [number, number, number],
  ];
  fit: BlurFitQuality;
}

/** Reason a photometric fit or blur estimate declined (Rust `BlurDecline`). */
export type BlurDecline =
  | "NoGeometry"
  | "PatternUnknown"
  | "TooFewPixels"
  | "NotConverged"
  | "Singular"
  | "TooBlurred"
  | "Unresolved"
  | "SharperThanPixel"
  | "PolarityMismatch";

/** Full per-corner photometric fit output (Rust `CornerPhotometricFit`). */
export interface CornerPhotometricFit {
  position: Point2;
  position_covariance: PositionCovariance;
  axes: [AxisEstimate, AxisEstimate];
  blur: CornerBlur | null;
  blur_decline: BlurDecline | null;
  display_blur: BlurKernel | null;
  fit: BlurFitQuality;
  gamma: number | null;
  ink_bleed_cells: number | null;
  scatter_correction_px: [number, number] | null;
}

/** 6-coefficient 2-D polynomial vector `[1, u, v, u², u·v, v²]`. */
export type BlurFieldPolyCoeffs = [
  number,
  number,
  number,
  number,
  number,
  number,
];

/** Smooth 2-D polynomial surface over converged corner blurs (Rust `BlurField`). */
export interface BlurField {
  center: [number, number];
  scale: number;
  degree: number;
  coeffs: [BlurFieldPolyCoeffs, BlurFieldPolyCoeffs, BlurFieldPolyCoeffs];
  sample_count: number;
}

/** Board-wide photometric refinement output (Rust `BoardPhotometricRefinement`). */
export interface BoardPhotometricRefinement {
  corners: Array<{ Ok: CornerPhotometricFit } | { Err: BlurDecline }>;
  blur_field: BlurField | null;
}

/** Envelope returned by the WASM `refine_*_corners` functions. */
export interface RefinedDetection<D> {
  detection: D;
  refinement: BoardPhotometricRefinement;
}
