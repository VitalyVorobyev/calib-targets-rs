//! Board specification for a PuzzleBoard target.
//!
//! A *PuzzleBoard* is physically a checkerboard of `rows × cols` squares
//! (inner chessboard corners: `(rows - 1) × (cols - 1)`). The committed master
//! pattern is [`MASTER_ROWS`]×[`MASTER_COLS`] = 501×501 squares. Any printable
//! board is a contiguous sub-rectangle of the master pattern, anchored at
//! `(origin_row, origin_col)` on the master.

use serde::{Deserialize, Serialize};

/// Number of rows in the master PuzzleBoard pattern.
pub const MASTER_ROWS: u32 = 501;
/// Number of columns in the master PuzzleBoard pattern.
pub const MASTER_COLS: u32 = 501;

/// Specification of a printable PuzzleBoard.
///
/// `rows` and `cols` are **square counts** — the inner-corner grid has
/// `(rows - 1) × (cols - 1)` corners.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PuzzleBoardSpec {
    /// Number of squares vertically.
    #[cfg_attr(feature = "schemars", schemars(range(min = 4, max = 501)))]
    pub rows: u32,
    /// Number of squares horizontally.
    #[cfg_attr(feature = "schemars", schemars(range(min = 4, max = 501)))]
    pub cols: u32,
    /// Physical size of one square (typically millimetres in board frame).
    #[cfg_attr(feature = "schemars", schemars(extend("exclusiveMinimum" = 0.0)))]
    pub cell_size: f32,
    /// Row offset into the 501×501 master pattern from which this board is cut.
    /// `origin_row + rows` must not exceed 501.
    #[serde(default)]
    #[cfg_attr(feature = "schemars", schemars(range(max = 500)))]
    pub origin_row: u32,
    /// Column offset into the 501×501 master pattern from which this board is cut.
    /// `origin_col + cols` must not exceed 501.
    #[serde(default)]
    #[cfg_attr(feature = "schemars", schemars(range(max = 500)))]
    pub origin_col: u32,
}

/// Errors returned by [`PuzzleBoardSpec::new`] and by
/// [`PuzzleBoardDetector::new`](crate::PuzzleBoardDetector::new) (the latter
/// also surfaces an invalid embedded configuration via
/// [`PuzzleBoardSpecError::Chessboard`] and [`PuzzleBoardSpecError::ChessConfig`]).
#[non_exhaustive]
#[derive(thiserror::Error, Debug)]
pub enum PuzzleBoardSpecError {
    /// The embedded chessboard detector configuration
    /// ([`PuzzleBoardParams::chessboard`](crate::PuzzleBoardParams)) is one the
    /// chessboard stage cannot honour.
    #[error("invalid chessboard configuration: {0}")]
    Chessboard(#[from] calib_targets_chessboard::ChessboardParamsError),
    /// The corner detector configuration
    /// ([`PuzzleBoardParams::chess`](crate::PuzzleBoardParams::chess)) is invalid.
    #[error("invalid corner detector configuration: {0}")]
    ChessConfig(#[from] calib_targets_core::ChessConfigError),
    /// `rows` or `cols` is below 4, the smallest window the master code
    /// distinguishes at a fixed orientation. Note that a *detector* needs more
    /// than this — see
    /// [`min_window`](crate::PuzzleBoardDecodeConfig::min_window), which
    /// defaults to 7 because a smaller window is not unique once the four
    /// board orientations a camera can actually observe are searched too.
    #[error("rows and cols must be >= 4")]
    TooSmall,
    /// The board dimensions do not fit inside the 501×501 master pattern.
    #[error("rows * cols exceeds the master 501×501 pattern")]
    TooLarge,
    /// The board, placed at its requested origin, runs off the master pattern.
    #[error(
        "origin (rows={origin_row}, cols={origin_col}) plus board size exceeds master pattern"
    )]
    OriginOutOfRange {
        /// Requested row origin into the master pattern.
        origin_row: u32,
        /// Requested column origin into the master pattern.
        origin_col: u32,
    },
    /// `cell_size` is not a finite, strictly-positive value.
    #[error("cell_size must be finite and > 0")]
    InvalidCellSize,
}

impl PuzzleBoardSpec {
    /// Declare the **whole** [`MASTER_ROWS`]×[`MASTER_COLS`] master pattern,
    /// given only the physical size of one square.
    ///
    /// This is the right default for detection. A PuzzleBoard identifies
    /// itself: the decoder recovers where the visible fragment sits on the
    /// master pattern, so there is no need to know — or guess — which
    /// sub-rectangle was printed. Any real board is a cut from the master, and
    /// the decode reports the origin it actually found.
    ///
    /// ```
    /// use calib_targets_puzzleboard::{PuzzleBoardParams, PuzzleBoardSpec};
    ///
    /// let spec = PuzzleBoardSpec::master(1.0)?;
    /// let params = PuzzleBoardParams::for_board(spec);
    /// # Ok::<(), calib_targets_puzzleboard::PuzzleBoardSpecError>(())
    /// ```
    ///
    /// The one case that wants a real board declared instead is
    /// [`PuzzleBoardSearchMode::FixedBoard`](crate::PuzzleBoardSearchMode::FixedBoard),
    /// which restricts the origin search to the declared rectangle. A declared
    /// master carries no such restriction, so it is the one shape for which
    /// `FixedBoard` is *slower* than the default
    /// [`Full`](crate::PuzzleBoardSearchMode::Full) search.
    pub fn master(cell_size: f32) -> Result<Self, PuzzleBoardSpecError> {
        Self::with_origin(MASTER_ROWS, MASTER_COLS, cell_size, 0, 0)
    }

    /// Build a spec anchored at origin `(0, 0)` on the master pattern.
    pub fn new(rows: u32, cols: u32, cell_size: f32) -> Result<Self, PuzzleBoardSpecError> {
        Self::with_origin(rows, cols, cell_size, 0, 0)
    }

    /// Build a spec anchored at an arbitrary origin on the master pattern.
    pub fn with_origin(
        rows: u32,
        cols: u32,
        cell_size: f32,
        origin_row: u32,
        origin_col: u32,
    ) -> Result<Self, PuzzleBoardSpecError> {
        if rows < 4 || cols < 4 {
            return Err(PuzzleBoardSpecError::TooSmall);
        }
        if rows > MASTER_ROWS || cols > MASTER_COLS {
            return Err(PuzzleBoardSpecError::TooLarge);
        }
        if origin_row + rows > MASTER_ROWS || origin_col + cols > MASTER_COLS {
            return Err(PuzzleBoardSpecError::OriginOutOfRange {
                origin_row,
                origin_col,
            });
        }
        if !cell_size.is_finite() || cell_size <= 0.0 {
            return Err(PuzzleBoardSpecError::InvalidCellSize);
        }
        Ok(Self {
            rows,
            cols,
            cell_size,
            origin_row,
            origin_col,
        })
    }

    /// Expected number of **inner** corner rows (`rows - 1`).
    #[inline]
    pub fn inner_rows(&self) -> u32 {
        self.rows - 1
    }

    /// Expected number of **inner** corner columns (`cols - 1`).
    #[inline]
    pub fn inner_cols(&self) -> u32 {
        self.cols - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_tiny_board() {
        assert!(matches!(
            PuzzleBoardSpec::new(3, 10, 1.0),
            Err(PuzzleBoardSpecError::TooSmall)
        ));
    }

    #[test]
    fn rejects_out_of_master() {
        assert!(matches!(
            PuzzleBoardSpec::new(502, 10, 1.0),
            Err(PuzzleBoardSpecError::TooLarge)
        ));
    }

    #[test]
    fn origin_must_fit() {
        assert!(matches!(
            PuzzleBoardSpec::with_origin(10, 10, 1.0, 495, 0),
            Err(PuzzleBoardSpecError::OriginOutOfRange { .. })
        ));
    }

    #[test]
    fn cell_size_positive() {
        assert!(matches!(
            PuzzleBoardSpec::new(10, 10, 0.0),
            Err(PuzzleBoardSpecError::InvalidCellSize)
        ));
    }

    #[test]
    fn valid_spec() {
        let s = PuzzleBoardSpec::new(12, 12, 1.0).unwrap();
        assert_eq!(s.inner_rows(), 11);
        assert_eq!(s.inner_cols(), 11);
    }

    #[test]
    fn master_declares_the_whole_pattern() {
        let s = PuzzleBoardSpec::master(2.5).unwrap();
        assert_eq!(s.rows, MASTER_ROWS);
        assert_eq!(s.cols, MASTER_COLS);
        assert_eq!(s.origin_row, 0);
        assert_eq!(s.origin_col, 0);
        assert_eq!(s.cell_size, 2.5);
        assert_eq!(
            s,
            PuzzleBoardSpec::new(MASTER_ROWS, MASTER_COLS, 2.5).unwrap()
        );
    }

    #[test]
    fn master_still_validates_cell_size() {
        assert!(matches!(
            PuzzleBoardSpec::master(f32::NAN),
            Err(PuzzleBoardSpecError::InvalidCellSize)
        ));
    }
}
