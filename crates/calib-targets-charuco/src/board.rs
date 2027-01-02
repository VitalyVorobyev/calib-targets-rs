//! Board specification and layout helpers for ChArUco.

use calib_targets_aruco::{resolve_dictionary, Dictionary};
use calib_targets_core::Coord;
use nalgebra::Point2;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Marker placement scheme for the board.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum MarkerLayout {
    /// OpenCV-style ChArUco layout:
    /// - markers are placed on white squares only (assuming top-left square is black),
    /// - marker IDs are assigned sequentially in row-major order over those squares.
    ///
    /// This is OpenCV's **modern** pattern — its default since 4.6 — so marker
    /// 0 sits at column 1 of the top row. It is *not* `setLegacyPattern(true)`,
    /// which inverts the parity and places a white square, carrying marker 0,
    /// at `(0, 0)`. Only the modern pattern is implemented; a board printed
    /// with the legacy parity will not match these IDs.
    #[serde(rename = "opencv_charuco", alias = "open_cv_charuco")]
    #[default]
    OpenCvCharuco,
}

/// Static ChArUco board specification.
///
/// `rows`/`cols` are **square counts** (not inner corner counts).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct CharucoBoardSpec {
    /// Number of board squares vertically.
    #[cfg_attr(feature = "schemars", schemars(range(min = 2)))]
    pub rows: u32,
    /// Number of board squares horizontally.
    #[cfg_attr(feature = "schemars", schemars(range(min = 2)))]
    pub cols: u32,
    /// Side length of one square, in the caller's world units (e.g. mm).
    #[cfg_attr(feature = "schemars", schemars(extend("exclusiveMinimum" = 0.0)))]
    pub cell_size: f32,
    /// Marker side length as a fraction of the square side, in `(0, 1]`.
    #[cfg_attr(feature = "schemars", schemars(extend("exclusiveMinimum" = 0.0)))]
    #[cfg_attr(feature = "schemars", schemars(range(max = 1.0)))]
    pub marker_size_rel: f32,
    /// The ArUco dictionary the board's markers are drawn from.
    pub dictionary: Dictionary,
    /// How markers are placed and numbered on the board.
    #[serde(default)]
    pub marker_layout: MarkerLayout,
    /// Width, in marker cells, of the black border ring printed around each
    /// marker payload. OpenCV's `borderBits`, and 1 on virtually every board.
    ///
    /// This is a physical property of the printed target, not a tuning knob:
    /// the decoder samples `marker_size + 2 * border_bits` cells per marker, so
    /// a board printed with a wider ring is undecodable unless the spec says
    /// so. The printable spec carries the same field, and
    /// `calib-targets-print` round-trips it through
    /// [`CharucoBoardSpec`] in both directions.
    #[serde(default = "default_border_bits")]
    #[cfg_attr(feature = "schemars", schemars(range(min = 1)))]
    pub border_bits: usize,
}

pub(crate) fn default_border_bits() -> usize {
    1
}

impl CharucoBoardSpec {
    /// Build a board spec from its square counts, square size, marker scale,
    /// and dictionary. The marker layout defaults to [`MarkerLayout`]'s default
    /// (OpenCV ChArUco); override it with [`CharucoBoardSpec::with_marker_layout`].
    pub fn new(
        rows: u32,
        cols: u32,
        cell_size: f32,
        marker_size_rel: f32,
        dictionary: Dictionary,
    ) -> Self {
        Self {
            rows,
            cols,
            cell_size,
            marker_size_rel,
            dictionary,
            marker_layout: MarkerLayout::default(),
            border_bits: default_border_bits(),
        }
    }

    /// Override the marker placement / numbering scheme.
    #[must_use]
    pub fn with_marker_layout(mut self, marker_layout: MarkerLayout) -> Self {
        self.marker_layout = marker_layout;
        self
    }

    /// Override the marker border ring width, in marker cells.
    ///
    /// Must match the printed board; see [`CharucoBoardSpec::border_bits`].
    #[must_use]
    pub fn with_border_bits(mut self, border_bits: usize) -> Self {
        self.border_bits = border_bits;
        self
    }
}

/// Board specification validation errors.
#[non_exhaustive]
#[derive(thiserror::Error, Debug)]
pub enum CharucoBoardError {
    /// `rows` or `cols` is below the 2-square minimum.
    #[error("rows and cols must be >= 2")]
    InvalidSize,
    /// `cell_size` is not strictly positive.
    #[error("cell_size must be > 0")]
    InvalidCellSize,
    /// `marker_size_rel` is outside the valid `(0, 1]` range.
    #[error("marker_size_rel must be in (0, 1]")]
    InvalidMarkerSizeRel,
    /// `border_bits` is zero; a marker needs at least one border cell to be
    /// distinguishable from the white square it sits on.
    #[error("border_bits must be >= 1")]
    InvalidBorderBits,
    /// The supplied dictionary contains no marker codes.
    #[error("dictionary has no codes")]
    EmptyDictionary,
    /// The dictionary has fewer codes than the board has marker squares.
    #[error("board needs {needed} markers, dictionary has {available}")]
    NotEnoughDictionaryCodes {
        /// Number of marker squares on the board.
        needed: usize,
        /// Number of codes available in the dictionary.
        available: usize,
    },
    /// The embedded chessboard detector configuration is invalid.
    #[error("invalid chessboard configuration: {0}")]
    Chessboard(#[from] calib_targets_chessboard::ChessboardParamsError),
    /// The corner detector configuration
    /// ([`CharucoParams::chess`](crate::CharucoParams::chess)) is invalid.
    #[error("invalid corner detector configuration: {0}")]
    ChessConfig(#[from] calib_targets_core::ChessConfigError),
}

/// Errors from loading a board specification via [`load_board_spec_any`].
#[non_exhaustive]
#[derive(thiserror::Error, Debug)]
pub enum BoardSpecLoadError {
    /// The underlying file read failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The board JSON could not be parsed.
    #[error("parse error: {0}")]
    Parse(#[from] serde_json::Error),
    /// The board JSON is missing a required field (named by the payload).
    #[error("board JSON is missing required field '{0}'")]
    MissingField(&'static str),
    /// The named dictionary is not a known built-in dictionary.
    #[error("unknown dictionary '{0}' (tried '{0}' and 'DICT_{0}')")]
    UnknownDictionary(String),
}

#[derive(Debug, Deserialize)]
struct RawBoardSpec {
    ncols: u32,
    nrows: u32,
    cellsize_mm: f32,
    marker_scale: f32,
    dict: String,
    #[serde(default)]
    layout: Option<MarkerLayout>,
    #[serde(default)]
    border_bits: Option<usize>,
}

impl RawBoardSpec {
    fn into_spec(self) -> Result<CharucoBoardSpec, BoardSpecLoadError> {
        let dict = resolve_dictionary(&self.dict)
            .ok_or_else(|| BoardSpecLoadError::UnknownDictionary(self.dict.clone()))?;
        Ok(CharucoBoardSpec {
            rows: self.nrows,
            cols: self.ncols,
            cell_size: self.cellsize_mm,
            marker_size_rel: self.marker_scale,
            dictionary: dict,
            marker_layout: self.layout.unwrap_or_default(),
            border_bits: self.border_bits.unwrap_or_else(default_border_bits),
        })
    }
}

/// Load a [`CharucoBoardSpec`] from JSON accepting either the flat
/// `board.json` layout (`{"ncols": ..., "dict": "..."}`) or the nested
/// `config.json` layout (`{"target": {"ncols": ..., "dict": "..."}}`).
///
/// Field names follow the printing-tool convention:
/// `ncols`, `nrows`, `cellsize_mm`, `marker_scale`, `dict`, optional `layout`.
pub fn load_board_spec_any(path: impl AsRef<Path>) -> Result<CharucoBoardSpec, BoardSpecLoadError> {
    let raw = std::fs::read_to_string(path.as_ref())?;
    let value: serde_json::Value = serde_json::from_str(&raw)?;

    let board_value = if let Some(inner) = value.get("target") {
        inner.clone()
    } else {
        value
    };

    let spec: RawBoardSpec = serde_json::from_value(board_value)?;
    spec.into_spec()
}

/// Precomputed board mapping helpers.
#[derive(Clone, Debug)]
pub struct CharucoBoard {
    spec: CharucoBoardSpec,
    marker_positions: Vec<Coord>,
    /// Reverse lookup: board square `(i, j)` → marker id. Keyed as
    /// `j * cols + i` so `None` ⇒ no marker at that square (a black square
    /// in the OpenCV layout).
    id_at_square: Vec<Option<u32>>,
}

impl CharucoBoard {
    /// Validate and create a board from a spec.
    pub fn new(spec: CharucoBoardSpec) -> Result<Self, CharucoBoardError> {
        if spec.rows < 2 || spec.cols < 2 {
            return Err(CharucoBoardError::InvalidSize);
        }
        if !spec.cell_size.is_finite() || spec.cell_size <= 0.0 {
            return Err(CharucoBoardError::InvalidCellSize);
        }
        if !spec.marker_size_rel.is_finite()
            || spec.marker_size_rel <= 0.0
            || spec.marker_size_rel > 1.0
        {
            return Err(CharucoBoardError::InvalidMarkerSizeRel);
        }
        if spec.border_bits == 0 {
            return Err(CharucoBoardError::InvalidBorderBits);
        }
        if spec.dictionary.codes().is_empty() {
            return Err(CharucoBoardError::EmptyDictionary);
        }

        let marker_positions = match spec.marker_layout {
            MarkerLayout::OpenCvCharuco => open_cv_charuco_marker_positions(spec.rows, spec.cols),
        };

        let needed = marker_positions.len();
        let available = spec.dictionary.codes().len();
        if available < needed {
            return Err(CharucoBoardError::NotEnoughDictionaryCodes { needed, available });
        }

        let mut id_at_square = vec![None; (spec.rows as usize) * (spec.cols as usize)];
        for (id, bc) in marker_positions.iter().enumerate() {
            if bc.u < 0 || bc.v < 0 {
                continue;
            }
            let i = bc.u as usize;
            let j = bc.v as usize;
            if i >= spec.cols as usize || j >= spec.rows as usize {
                continue;
            }
            id_at_square[j * spec.cols as usize + i] = Some(id as u32);
        }

        Ok(Self {
            spec,
            marker_positions,
            id_at_square,
        })
    }

    /// Return the underlying board specification.
    #[inline]
    pub fn spec(&self) -> CharucoBoardSpec {
        self.spec
    }

    /// Expected number of *inner* chessboard corners in vertical direction.
    #[inline]
    pub fn expected_inner_rows(&self) -> u32 {
        self.spec.rows - 1
    }

    /// Expected number of *inner* chessboard corners in horizontal direction.
    #[inline]
    pub fn expected_inner_cols(&self) -> u32 {
        self.spec.cols - 1
    }

    /// Mapping from marker id -> board cell (square) coordinates.
    #[inline]
    pub fn marker_position(&self, id: u32) -> Option<Coord> {
        self.marker_positions.get(id as usize).cloned()
    }

    /// Square-cell coordinates `(sx, sy)` for the given marker id.
    ///
    /// These are chessboard square indices in the board coordinate system.
    pub fn marker_cell(&self, marker_id: i32) -> Option<(usize, usize)> {
        let id = u32::try_from(marker_id).ok()?;
        let bc = self.marker_position(id)?;
        let sx = usize::try_from(bc.u).ok()?;
        let sy = usize::try_from(bc.v).ok()?;
        Some((sx, sy))
    }

    /// Return the four surrounding ChArUco corner ids for a marker (TL, TR, BR, BL).
    ///
    /// Returns `None` if the marker is unknown or lies on the board border
    /// (i.e. not surrounded by 4 internal intersections).
    pub fn marker_surrounding_charuco_corners(&self, marker_id: i32) -> Option<[usize; 4]> {
        let (sx, sy) = self.marker_cell(marker_id)?;
        marker_surrounding_charuco_corners_for_cell(
            self.spec.cols as usize,
            self.spec.rows as usize,
            sx,
            sy,
        )
    }

    /// Number of markers on the board.
    #[inline]
    pub fn marker_count(&self) -> usize {
        self.marker_positions.len()
    }

    /// Reverse lookup: marker id at a given board square coordinate, if any.
    ///
    /// Returns `None` for out-of-range `bc` and for squares where the board
    /// layout places no marker (e.g. black squares in the OpenCV layout).
    #[inline]
    pub fn marker_id_at(&self, bc: Coord) -> Option<u32> {
        if bc.u < 0 || bc.v < 0 {
            return None;
        }
        let i = bc.u as usize;
        let j = bc.v as usize;
        if i >= self.spec.cols as usize || j >= self.spec.rows as usize {
            return None;
        }
        self.id_at_square[j * self.spec.cols as usize + i]
    }

    /// Iterate all marker `(id, position)` pairs for this board.
    pub fn iter_marker_positions(&self) -> impl Iterator<Item = (u32, Coord)> + '_ {
        self.marker_positions
            .iter()
            .enumerate()
            .map(|(id, bc)| (id as u32, *bc))
    }

    /// Convert a board **corner coordinate** `(i, j)` into a ChArUco corner id.
    ///
    /// Returns `None` if the corner is outside the inner corner range.
    pub fn charuco_corner_id_from_board_corner(&self, i: i32, j: i32) -> Option<u32> {
        let cols = i32::try_from(self.spec.cols).ok()?;
        let rows = i32::try_from(self.spec.rows).ok()?;

        if i <= 0 || j <= 0 || i >= cols || j >= rows {
            return None;
        }

        let inner_cols = cols - 1;
        let ii = i - 1;
        let jj = j - 1;
        Some((jj as u32) * (inner_cols as u32) + (ii as u32))
    }

    /// Physical 2D point (board plane) for a ChArUco corner id.
    ///
    /// Coordinates are in the board reference frame with origin at the top-left board corner.
    pub fn charuco_object_xy(&self, id: u32) -> Option<Point2<f32>> {
        let cols = self.spec.cols.checked_sub(1)?; // inner corner cols
        let rows = self.spec.rows.checked_sub(1)?; // inner corner rows
        let count = cols.checked_mul(rows)?;
        if id >= count {
            return None;
        }
        let i = (id % cols) as f32 + 1.0;
        let j = (id / cols) as f32 + 1.0;
        Some(Point2::new(
            i * self.spec.cell_size,
            j * self.spec.cell_size,
        ))
    }
}

/// True if `(ix, iy)` is an internal intersection for a board with `squares_x` × `squares_y`.
pub(crate) fn is_internal_intersection(
    squares_x: usize,
    squares_y: usize,
    ix: usize,
    iy: usize,
) -> bool {
    squares_x >= 2
        && squares_y >= 2
        && (1..=squares_x - 1).contains(&ix)
        && (1..=squares_y - 1).contains(&iy)
}

/// Row-major ChArUco corner id for an internal intersection `(ix, iy)`.
pub(crate) fn charuco_corner_id(
    squares_x: usize,
    squares_y: usize,
    ix: usize,
    iy: usize,
) -> Option<usize> {
    if !is_internal_intersection(squares_x, squares_y, ix, iy) {
        return None;
    }
    let stride = squares_x.checked_sub(1)?;
    let ix0 = ix.checked_sub(1)?;
    let iy0 = iy.checked_sub(1)?;
    Some(iy0 * stride + ix0)
}

fn marker_surrounding_charuco_corners_for_cell(
    squares_x: usize,
    squares_y: usize,
    sx: usize,
    sy: usize,
) -> Option<[usize; 4]> {
    if squares_x < 2 || squares_y < 2 {
        return None;
    }
    if sx == 0 || sy == 0 {
        return None;
    }
    if sx + 1 >= squares_x || sy + 1 >= squares_y {
        return None;
    }
    let tl = charuco_corner_id(squares_x, squares_y, sx, sy)?;
    let tr = charuco_corner_id(squares_x, squares_y, sx + 1, sy)?;
    let br = charuco_corner_id(squares_x, squares_y, sx + 1, sy + 1)?;
    let bl = charuco_corner_id(squares_x, squares_y, sx, sy + 1)?;
    Some([tl, tr, br, bl])
}

fn open_cv_charuco_marker_positions(rows: u32, cols: u32) -> Vec<Coord> {
    let mut out = Vec::new();
    for j in 0..(rows as i32) {
        for i in 0..(cols as i32) {
            // OpenCV: top-left square is black => white squares have (i+j) odd.
            if ((i + j) & 1) == 1 {
                out.push(Coord::new(i, j));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use calib_targets_aruco::builtins;

    fn build_board() -> CharucoBoard {
        let dict = builtins::builtin_dictionary("DICT_4X4_50").expect("dict");
        CharucoBoard::new(CharucoBoardSpec {
            rows: 5,
            cols: 6,
            cell_size: 1.0,
            marker_size_rel: 0.75,
            dictionary: dict,
            marker_layout: MarkerLayout::OpenCvCharuco,
            border_bits: default_border_bits(),
        })
        .expect("board")
    }

    fn build_board_1000() -> CharucoBoard {
        let dict = builtins::builtin_dictionary("DICT_4X4_1000").expect("dict");
        CharucoBoard::new(CharucoBoardSpec {
            rows: 22,
            cols: 22,
            cell_size: 1.0,
            marker_size_rel: 0.75,
            dictionary: dict,
            marker_layout: MarkerLayout::OpenCvCharuco,
            border_bits: default_border_bits(),
        })
        .expect("board")
    }

    #[test]
    fn marker_surrounding_charuco_corners_matches_expected() {
        let board = build_board();
        let marker_id = 4;
        let cell = board.marker_cell(marker_id).expect("marker cell");
        assert_eq!(cell, (2, 1));

        let corners = board
            .marker_surrounding_charuco_corners(marker_id)
            .expect("corners");
        assert_eq!(corners, [1, 2, 7, 6]);
    }

    #[test]
    fn border_marker_has_no_four_corner_neighborhood() {
        let board = build_board();
        let marker_id = 0;
        let cell = board.marker_cell(marker_id).expect("marker cell");
        assert_eq!(cell, (1, 0));
        assert!(board
            .marker_surrounding_charuco_corners(marker_id)
            .is_none());
    }

    #[test]
    fn marker_22() {
        let board = build_board_1000();
        let marker_id = 22;
        let cell = board.marker_cell(marker_id).expect("marker cell");
        assert_eq!(cell, (1, 2));
        let corners = board
            .marker_surrounding_charuco_corners(marker_id)
            .expect("corners");
        assert_eq!(corners, [21, 22, 43, 42]);
    }
}
