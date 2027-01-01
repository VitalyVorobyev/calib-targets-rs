//! All `ct_*_t` ABI types: points, grids, images, optional wrappers,
//! constant identifiers, result structs, and parameter structs.
//!
//! Nothing in this module depends on any Rust detection crate — it is
//! purely the C-visible data layout.

/// ABI boolean false.
pub const CT_FALSE: u32 = 0;
/// ABI boolean true.
pub const CT_TRUE: u32 = 1;

/// Fixed dictionary identifier type for built-in marker dictionaries.
pub type ct_dictionary_id_t = u32;
pub const CT_DICTIONARY_DICT_4X4_50: ct_dictionary_id_t = 1;
pub const CT_DICTIONARY_DICT_4X4_100: ct_dictionary_id_t = 2;
pub const CT_DICTIONARY_DICT_4X4_250: ct_dictionary_id_t = 3;
pub const CT_DICTIONARY_DICT_4X4_1000: ct_dictionary_id_t = 4;
pub const CT_DICTIONARY_DICT_5X5_50: ct_dictionary_id_t = 5;
pub const CT_DICTIONARY_DICT_5X5_100: ct_dictionary_id_t = 6;
pub const CT_DICTIONARY_DICT_5X5_250: ct_dictionary_id_t = 7;
pub const CT_DICTIONARY_DICT_5X5_1000: ct_dictionary_id_t = 8;
pub const CT_DICTIONARY_DICT_6X6_50: ct_dictionary_id_t = 9;
pub const CT_DICTIONARY_DICT_6X6_100: ct_dictionary_id_t = 10;
pub const CT_DICTIONARY_DICT_6X6_250: ct_dictionary_id_t = 11;
pub const CT_DICTIONARY_DICT_6X6_1000: ct_dictionary_id_t = 12;
pub const CT_DICTIONARY_DICT_7X7_50: ct_dictionary_id_t = 13;
pub const CT_DICTIONARY_DICT_7X7_100: ct_dictionary_id_t = 14;
pub const CT_DICTIONARY_DICT_7X7_250: ct_dictionary_id_t = 15;
pub const CT_DICTIONARY_DICT_7X7_1000: ct_dictionary_id_t = 16;
pub const CT_DICTIONARY_DICT_APRILTAG_16H5: ct_dictionary_id_t = 17;
pub const CT_DICTIONARY_DICT_APRILTAG_25H9: ct_dictionary_id_t = 18;
pub const CT_DICTIONARY_DICT_APRILTAG_36H10: ct_dictionary_id_t = 19;
pub const CT_DICTIONARY_DICT_APRILTAG_36H11: ct_dictionary_id_t = 20;
pub const CT_DICTIONARY_DICT_ARUCO_MIP_36H12: ct_dictionary_id_t = 21;
pub const CT_DICTIONARY_DICT_ARUCO_ORIGINAL: ct_dictionary_id_t = 22;

/// Image copy the corner search runs on. No scale is `0`, so a
/// zero-initialised `ct_chess_config_t` is a configuration error.
pub type ct_search_scale_t = u32;
/// Search an image of half the size: faster on large images. Images too small
/// for it are searched as by `CT_SCALE_FULL`.
pub const CT_SCALE_HALF: ct_search_scale_t = 1;
/// Search the image as it is (the default).
pub const CT_SCALE_FULL: ct_search_scale_t = 2;
/// Search a copy enlarged twice, for squares too small for the detector.
pub const CT_SCALE_DOUBLE: ct_search_scale_t = 3;
/// Search a copy enlarged three times.
pub const CT_SCALE_TRIPLE: ct_search_scale_t = 4;
/// Search a copy enlarged four times.
pub const CT_SCALE_QUADRUPLE: ct_search_scale_t = 5;

/// Image refiner that places each corner.
pub type ct_image_refiner_t = u32;
/// Keep every corner at the center of mass of the detector's response.
pub const CT_IMAGE_REFINER_NONE: ct_image_refiner_t = 0;
/// Place each corner at the saddle point of a quadratic surface fitted to the
/// patch around it (the default, with radius 2).
pub const CT_IMAGE_REFINER_SADDLE_POINT: ct_image_refiner_t = 1;

/// What happens to a corner the image refiner rejects.
pub type ct_on_reject_t = u32;
/// Drop the corner.
pub const CT_ON_REJECT_DROP: ct_on_reject_t = 0;
/// Keep the corner at the center of mass of the detector's response (the
/// default).
pub const CT_ON_REJECT_KEEP_CENTER_OF_MASS: ct_on_reject_t = 1;

/// Method that fits the two grid axes of each corner.
pub type ct_orientation_method_t = u32;
/// Fit 16 samples on a ring (the default).
pub const CT_ORIENTATION_RING_FIT: ct_orientation_method_t = 0;
/// Fit every pixel around the corner: more accurate, several times slower.
pub const CT_ORIENTATION_DISK_FIT: ct_orientation_method_t = 1;
/// Skip the fit. The detectors of this library need the axes and find no board
/// without them.
pub const CT_ORIENTATION_NONE: ct_orientation_method_t = 2;

/// Fixed board marker-layout identifier type.
pub type ct_marker_layout_t = u32;
pub const CT_MARKER_LAYOUT_OPENCV_CHARUCO: ct_marker_layout_t = 1;

/// Fixed target kind identifier type.
pub type ct_target_kind_t = u32;
pub const CT_TARGET_KIND_CHESSBOARD: ct_target_kind_t = 1;
pub const CT_TARGET_KIND_CHARUCO: ct_target_kind_t = 2;
pub const CT_TARGET_KIND_CHECKERBOARD_MARKER: ct_target_kind_t = 3;
pub const CT_TARGET_KIND_PUZZLEBOARD: ct_target_kind_t = 4;

/// Fixed PuzzleBoard search-mode identifier type.
pub type ct_puzzleboard_search_mode_t = u32;
pub const CT_PUZZLEBOARD_SEARCH_MODE_FULL: ct_puzzleboard_search_mode_t = 1;
pub const CT_PUZZLEBOARD_SEARCH_MODE_FIXED_BOARD: ct_puzzleboard_search_mode_t = 2;

/// Fixed PuzzleBoard scoring-mode identifier type.
pub type ct_puzzleboard_scoring_mode_t = u32;
pub const CT_PUZZLEBOARD_SCORING_MODE_HARD_WEIGHTED: ct_puzzleboard_scoring_mode_t = 1;
pub const CT_PUZZLEBOARD_SCORING_MODE_SOFT_LOG_LIKELIHOOD: ct_puzzleboard_scoring_mode_t = 2;

/// Fixed PuzzleBoard symmetry-mode identifier type.
pub type ct_puzzleboard_symmetry_mode_t = u32;
pub const CT_PUZZLEBOARD_SYMMETRY_MODE_ROTATIONS: ct_puzzleboard_symmetry_mode_t = 1;
pub const CT_PUZZLEBOARD_SYMMETRY_MODE_ROTATIONS_AND_REFLECTIONS: ct_puzzleboard_symmetry_mode_t =
    2;

/// Fixed circle polarity identifier type.
pub type ct_circle_polarity_t = u32;
pub const CT_CIRCLE_POLARITY_WHITE: ct_circle_polarity_t = 1;
pub const CT_CIRCLE_POLARITY_BLACK: ct_circle_polarity_t = 2;

/// Explicit status codes returned by exported functions.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ct_status_t {
    CT_STATUS_OK = 0,
    CT_STATUS_NOT_FOUND = 1,
    CT_STATUS_INVALID_ARGUMENT = 2,
    CT_STATUS_BUFFER_TOO_SMALL = 3,
    CT_STATUS_CONFIG_ERROR = 4,
    CT_STATUS_INTERNAL_ERROR = 255,
}

/// Optional `uint32_t` convention used by fixed ABI structs.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ct_optional_u32_t {
    pub has_value: u32,
    pub value: u32,
}

impl ct_optional_u32_t {
    pub const fn none() -> Self {
        Self {
            has_value: CT_FALSE,
            value: 0,
        }
    }

    pub const fn some(value: u32) -> Self {
        Self {
            has_value: CT_TRUE,
            value,
        }
    }
}

/// Optional `float` convention used by fixed ABI structs.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_optional_f32_t {
    pub has_value: u32,
    pub value: f32,
}

impl ct_optional_f32_t {
    pub const fn none() -> Self {
        Self {
            has_value: CT_FALSE,
            value: 0.0,
        }
    }

    pub const fn some(value: f32) -> Self {
        Self {
            has_value: CT_TRUE,
            value,
        }
    }
}

/// Shared grayscale image descriptor for `u8` image input.
///
/// `data` points to row-major pixels. `stride_bytes` may be greater than
/// `width` when rows are padded, but it must never be smaller than `width`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ct_gray_image_u8_t {
    pub width: u32,
    pub height: u32,
    pub stride_bytes: usize,
    pub data: *const u8,
}

impl ct_gray_image_u8_t {
    /// Validate the shared image descriptor before converting it into Rust data.
    pub fn validate(&self) -> Result<(), ct_status_t> {
        let width =
            usize::try_from(self.width).map_err(|_| ct_status_t::CT_STATUS_INVALID_ARGUMENT)?;
        let height =
            usize::try_from(self.height).map_err(|_| ct_status_t::CT_STATUS_INVALID_ARGUMENT)?;
        if width == 0 || height == 0 {
            return Err(ct_status_t::CT_STATUS_INVALID_ARGUMENT);
        }
        if self.data.is_null() {
            return Err(ct_status_t::CT_STATUS_INVALID_ARGUMENT);
        }
        if self.stride_bytes < width {
            return Err(ct_status_t::CT_STATUS_INVALID_ARGUMENT);
        }
        self.stride_bytes
            .checked_mul(height)
            .ok_or(ct_status_t::CT_STATUS_INVALID_ARGUMENT)?;
        width
            .checked_mul(height)
            .ok_or(ct_status_t::CT_STATUS_INVALID_ARGUMENT)?;
        Ok(())
    }
}

/// Fixed 2D point output.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_point2f_t {
    pub x: f32,
    pub y: f32,
}

/// Fixed integer grid coordinate output.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ct_grid_coords_t {
    pub i: i32,
    pub j: i32,
}

/// Fixed integer grid transform output.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ct_grid_transform_t {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
}

/// Fixed integer grid alignment output.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ct_grid_alignment_t {
    pub transform: ct_grid_transform_t,
    pub translation_i: i32,
    pub translation_j: i32,
}

/// Shared target-detection header.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ct_target_detection_t {
    pub kind: ct_target_kind_t,
    pub corners_len: usize,
}

/// How well one detection's corners agree with their grid neighbours
/// (`DetectionQuality` in Rust).
///
/// Each corner with at least six of its eight grid neighbours is predicted from
/// them alone (the intersection of the lines through its opposite neighbours);
/// the residual is the distance between the two. Use it to compare frames taken
/// with the same setup, not as a pass/fail test.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_detection_quality_t {
    /// Corners with a complete enough neighbourhood for the check.
    pub local_residual_count: usize,
    /// RMS residual length over those corners, px; unset when there are none.
    pub local_residual_rms_px: ct_optional_f32_t,
}

/// One detected labeled corner.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_labeled_corner_t {
    pub position: ct_point2f_t,
    pub has_grid: u32,
    pub grid: ct_grid_coords_t,
    pub id: ct_optional_u32_t,
    pub has_target_position: u32,
    pub target_position: ct_point2f_t,
    pub score: f32,
}

/// One decoded marker detection.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_marker_detection_t {
    pub id: u32,
    pub grid_cell: ct_grid_coords_t,
    pub rotation: u8,
    pub hamming: u8,
    pub _reserved0: [u8; 2],
    pub score: f32,
    pub border_score: f32,
    pub code: u64,
    pub inverted: u32,
    pub corners_rect: [ct_point2f_t; 4],
    pub has_corners_img: u32,
    pub corners_img: [ct_point2f_t; 4],
}

/// One expected marker circle on the board.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ct_marker_circle_spec_t {
    pub cell: ct_grid_coords_t,
    pub polarity: ct_circle_polarity_t,
}

/// One detected chessboard corner.
///
/// A chessboard corner is always labelled, so `grid` is unconditional —
/// there is no `has_grid` flag. `input_index` is the index of the source
/// ChESS corner in the detector's input slice.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_chessboard_corner_t {
    /// Sub-pixel image position.
    pub position: ct_point2f_t,
    /// Grid label (i, j).
    pub grid: ct_grid_coords_t,
    /// Index into the detector's input ChESS-corner slice.
    pub input_index: usize,
    /// Corner score.
    pub score: f32,
}

/// Chessboard detection header.
///
/// Carries the labelled-corner count plus the seed-derived grid pitch;
/// the corners themselves are copied into the caller-provided
/// `ct_chessboard_corner_t` array.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_chessboard_result_t {
    /// Number of labelled corners in the detection.
    pub corners_len: usize,
    /// Grid pitch in pixels, when known. Mirrors the stable
    /// `ChessboardDetection::cell_size` (the seed-derived square spacing).
    /// `has_value == CT_TRUE` carries the pitch; `CT_FALSE` means the
    /// detector did not record one (e.g. an empty / failed detection).
    pub cell_size: ct_optional_f32_t,
    /// Agreement of the corners with their grid neighbours.
    pub quality: ct_detection_quality_t,
}

/// ChArUco detection header.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_charuco_result_t {
    pub detection: ct_target_detection_t,
    pub markers_len: usize,
    pub alignment: ct_grid_alignment_t,
    /// Agreement of the corners with their grid neighbours.
    pub quality: ct_detection_quality_t,
}

/// Marker-board detection header.
///
/// Carries the facts a consumer needs to *use* a marker-board detection:
/// the labelled-corner header and the optional grid alignment. Detection
/// evidence (every scored circle hypothesis, the expected-to-detected
/// circle pairings, the per-corner provenance, the alignment-inlier count)
/// is intentionally not surfaced over the C ABI — it is the Rust
/// `MarkerBoardDiagnostics` channel, which has no FFI binding.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_marker_board_result_t {
    pub detection: ct_target_detection_t,
    pub has_alignment: u32,
    pub alignment: ct_grid_alignment_t,
    /// Agreement of the corners with their grid neighbours.
    pub quality: ct_detection_quality_t,
}

/// PuzzleBoard detection header and compact decode quality summary.
///
/// Carries the facts a consumer needs to *use* a PuzzleBoard detection.
/// Decode-internal evidence (winner/runner-up scores, the raw per-edge
/// observation dump) is intentionally not surfaced over the C ABI — it is
/// the Rust `PuzzleBoardDiagnostics` channel, which has no FFI binding.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_puzzleboard_result_t {
    pub detection: ct_target_detection_t,
    pub alignment: ct_grid_alignment_t,
    pub edges_observed: usize,
    pub edges_matched: usize,
    pub mean_bit_confidence: f32,
    pub bit_error_rate: f32,
    /// Distinct master bits the fragment reads. Both code maps repeat every
    /// three rows or columns, so this is `~6w` against `~2w²` sampled dots;
    /// `edges_observed / logical_bits` is the redundancy available.
    pub logical_bits: usize,
    /// Hamming error rate over `logical_bits`, after the period-3 replicas have
    /// been majority-voted. This is the rate the decoder's error budget gates.
    pub logical_bit_error_rate: f32,
    /// Fraction of confidence mass that lost its period-3 class vote — a
    /// read-quality meter computed before any pose hypothesis, so it is
    /// meaningful even when the decode is wrong. Near zero on a clean board.
    pub dot_dissent_rate: f32,
    pub master_origin_row: i32,
    pub master_origin_col: i32,
    /// Agreement of the corners with their grid neighbours.
    pub quality: ct_detection_quality_t,
}

/// Corner detector configuration, shared by every detector handle.
///
/// Start from `ct_chess_config_init_default` and change the fields your images
/// need. An unknown tag in any field is `CT_STATUS_CONFIG_ERROR`, and so is a
/// zero-initialised `ct_chess_config_t`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_chess_config_t {
    /// A corner needs a response above it, finite and `>= 0`. Lower it to get
    /// fainter corners, raise it to get fewer false ones.
    pub threshold: f32,
    /// One of the `CT_SCALE_*` constants.
    pub scale: ct_search_scale_t,
    /// One of the `CT_IMAGE_REFINER_*` constants.
    pub refiner: ct_image_refiner_t,
    /// Half-size of the saddle-point refiner's patch in image pixels, `1` to
    /// `255`; ignored without a refiner. The patch must hold the corner and
    /// nothing else.
    pub refiner_radius: u32,
    /// One of the `CT_ON_REJECT_*` constants; no effect without a refiner.
    pub on_reject: ct_on_reject_t,
    /// One of the `CT_ORIENTATION_*` constants.
    pub orientation: ct_orientation_method_t,
}

/// Chessboard detector parameters.
///
/// Mirrors `calib_targets::chessboard::ChessboardParams` field-for-field
/// (flat shape — no nested graph / orientation-clustering sub-structs
/// like the pre-v0.7.0 ABI). Use `ct_chessboard_params_init_default`
/// to populate a valid default-configured value rather than struct-
/// literal zero-initialisation.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_chessboard_params_t {
    // --- Stable core --------------------------------------------------------
    /// Minimum ChESS corner strength for the Stage-1 pre-filter. `0.0`
    /// (the zero-initialised default) disables the filter. Stable field.
    pub min_corner_strength: f32,
    /// Minimum labelled corners for a detection to be emitted. Stable field.
    pub min_labeled_corners: usize,
    /// Maximum number of returned components. Stable field.
    pub max_components: u32,

    // --- Advanced (opt-in, unstable) ---------------------------------------
    /// When `CT_TRUE`, the [`advanced`](Self::advanced) knobs below are
    /// applied on top of the detector defaults. When `CT_FALSE` (the
    /// zero-initialised default), `advanced` is ignored and the detector
    /// runs on its precision-by-construction default tuning.
    ///
    /// The advanced knobs are NOT covered by semver and may change between
    /// minor versions — see `calib_targets::chessboard::ChessboardAdvancedTuning`.
    /// Initialise from `ct_chessboard_params_default_values` before flipping
    /// this flag so the advanced fields start from valid defaults.
    pub has_advanced: u32,
    /// Opt-in, unstable per-stage tuning. Only read when
    /// [`has_advanced`](Self::has_advanced) is `CT_TRUE`.
    pub advanced: ct_chessboard_advanced_t,
}

/// Opt-in, **unstable** per-stage tuning knobs for the chessboard detector.
///
/// Mirrors the subset of `calib_targets::chessboard::ChessboardAdvancedTuning` exposed
/// over the C ABI. Only applied when
/// [`ct_chessboard_params_t::has_advanced`] is `CT_TRUE`. These knobs are NOT
/// covered by semver and may change between minor versions; treat them as an
/// escape hatch for a specific failing input, not a stable contract.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_chessboard_advanced_t {
    // ABI note (3.0.0): the pre-filter section is gone. Its only knob,
    // `max_fit_rms_ratio`, gated corners on the upstream `contrast` /
    // `fit_rms` descriptor fields, which chess-corners 1.0 removed with no
    // replacement. Corner-fit quality is now carried by the calibrated
    // per-axis sigma ceiling (`topological.max_axis_sigma_rad`), and raw
    // strength by the stable top-level `min_corner_strength`.

    // Cluster axes
    pub num_bins: usize,
    pub max_iters_2means: usize,
    pub cluster_tol_deg: f32,
    pub peak_min_separation_deg: f32,
    pub min_peak_weight_fraction: f32,

    // Grow
    pub attach_search_rel: f32,
    pub attach_axis_tol_deg: f32,
    pub attach_ambiguity_factor: f32,
    pub step_tol: f32,
    pub edge_axis_tol_deg: f32,

    // Validate
    pub line_min_members: usize,

    // Recall boosters
    pub enable_weak_cluster_rescue: u32,
    pub weak_cluster_tol_deg: f32,
    pub max_booster_iters: u32,
}

/// Full create-time configuration for the chessboard detector handle.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_chessboard_detector_config_t {
    pub chess: ct_chess_config_t,
    pub chessboard: ct_chessboard_params_t,
}

/// ChArUco board specification.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_charuco_board_spec_t {
    pub rows: u32,
    pub cols: u32,
    pub cell_size: f32,
    pub marker_size_rel: f32,
    pub dictionary: ct_dictionary_id_t,
    pub marker_layout: ct_marker_layout_t,
    /// Width of the black ring printed around each marker, in bit cells
    /// (`>= 1`; OpenCV boards use 1).
    pub border_bits: usize,
}

/// ChArUco detector parameters.
///
/// The marker sampling geometry comes from `charuco`: the marker's size
/// (`marker_size_rel`) and its ring width (`border_bits`). `inset_frac` is the
/// fraction of each bit cell ignored next to its edges, in `[0, 0.5)`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_charuco_detector_params_t {
    pub px_per_square: f32,
    pub chessboard: ct_chessboard_params_t,
    pub charuco: ct_charuco_board_spec_t,
    pub inset_frac: f32,
    pub min_marker_inliers: usize,
    pub grid_smoothness_threshold_rel: f32,
    pub corner_validation_threshold_rel: f32,
}

/// Full create-time configuration for the ChArUco detector handle.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_charuco_detector_config_t {
    pub chess: ct_chess_config_t,
    pub detector: ct_charuco_detector_params_t,
}

/// Circle-score parameters for marker-board detection.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_circle_score_params_t {
    pub patch_size: usize,
    pub ring_thickness_frac: f32,
    pub ring_radius_mul: f32,
    pub min_contrast: f32,
    pub samples: usize,
    pub center_search_px: i32,
}

/// Circle-match parameters for marker-board detection.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_circle_match_params_t {
    pub max_candidates_per_polarity: usize,
    pub min_offset_inliers: usize,
}

/// Fixed marker-board layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_marker_board_layout_t {
    pub rows: u32,
    pub cols: u32,
    pub cell_size: ct_optional_f32_t,
    pub circles: [ct_marker_circle_spec_t; 3],
    /// Printed disk diameter as a fraction of the square side (typically 0.5).
    /// Every radius the circle scorer probes is relative to this.
    pub circle_diameter_rel: f32,
}

/// Marker-board detector parameters.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_marker_board_params_t {
    pub board: ct_marker_board_layout_t,
    pub chessboard: ct_chessboard_params_t,
    pub circle_score: ct_circle_score_params_t,
    pub match_params: ct_circle_match_params_t,
    pub has_roi_cells: u32,
    pub roi_cells: [i32; 4],
}

/// PuzzleBoard board specification.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_puzzleboard_spec_t {
    pub rows: u32,
    pub cols: u32,
    pub cell_size: f32,
    pub origin_row: u32,
    pub origin_col: u32,
}

/// PuzzleBoard edge-bit decode parameters.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_puzzleboard_decode_config_t {
    pub min_window: u32,
    pub min_bit_confidence: f32,
    pub max_bit_error_rate: f32,
    pub search_all_components: u32,
    pub sample_radius_rel: f32,
    pub search_mode: ct_puzzleboard_search_mode_t,
    pub scoring_mode: ct_puzzleboard_scoring_mode_t,
    pub symmetry_mode: ct_puzzleboard_symmetry_mode_t,
    pub bit_likelihood_slope: f32,
    pub per_bit_floor: f32,
    pub alignment_min_margin: f32,
}

/// PuzzleBoard detector parameters.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_puzzleboard_params_t {
    pub chessboard: ct_chessboard_params_t,
    pub board: ct_puzzleboard_spec_t,
    pub decode: ct_puzzleboard_decode_config_t,
}

/// Full create-time configuration for the marker-board detector handle.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_marker_board_detector_config_t {
    pub chess: ct_chess_config_t,
    pub detector: ct_marker_board_params_t,
}

/// Full create-time configuration for the PuzzleBoard detector handle.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ct_puzzleboard_detector_config_t {
    pub chess: ct_chess_config_t,
    pub detector: ct_puzzleboard_params_t,
}
