# Understanding Detection Results

This chapter describes the corner fields every result type shares, what each
one means per target family, and when the optional ones are populated.

---

## Typed results and the shared `TargetDetection`

Every detector returns a typed result whose `corners` field holds a typed
corner:

| Family | Result | Corner |
|---|---|---|
| Chessboard | `ChessboardDetection` | `ChessboardCorner` |
| ChArUco | `CharucoDetection` | `CharucoCorner` |
| PuzzleBoard | `PuzzleBoardDetection` | `PuzzleBoardCorner` |
| PuzzlePole | `PuzzlePoleDetection` | `PuzzlePoleCorner` |
| Marker board | `MarkerBoardDetection` | `MarkerBoardCorner` |

A typed corner makes a field non-optional wherever its family always has it —
a `CharucoCorner` always has a `grid`, an `id` and a `target_position`.

`TargetDetection` is the shared carrier used by serialization, the C ABI and
the `target_detection()` adapter on every planar result:

```rust,ignore
pub struct TargetDetection {
    pub kind:    TargetKind,
    pub corners: Vec<LabeledCorner>,
}
```

`LabeledCorner` makes every field except `position` and `score` optional, so
one type fits all families:

```rust,ignore
pub struct LabeledCorner {
    pub position:        Point2<f32>,
    pub grid:            Option<Coord>, // { u, v }
    pub id:              Option<u32>,
    pub target_position: Option<Point2<f32>>,
    pub score:           f32,
}
```

Corner order:
- **Chessboard and marker board:** row-major by grid label, `(v, u)` ascending.
- **ChArUco:** by ascending `id`.
- **PuzzleBoard:** no guaranteed order; use `id` or `grid`.

---

## Corner fields

### `position`

Pixel coordinates of the detected corner in the input image.

- Origin: **top-left**.
- X axis: right; Y axis: down.
- Pixel centres are at integer coordinates: a corner on the boundary between
  pixel columns 15 and 16 is at `x = 15.5` (see [Conventions](conventions.md)).
- Sub-pixel accuracy; values are not rounded to integer pixels.

**ChArUco re-measured corners.** A ChArUco corner whose position disagrees with
the one its markers predict is re-measured near the prediction, with the same
localizer as the rest of the corners (the configured `chess` refiner). The
re-measurement is kept only if it agrees with the prediction, under the same
threshold that flagged the corner; otherwise the corner is dropped.

### `grid` — `(u, v)`

Integer corner coordinates. `u` runs along grid `i` (rightward), `v` along
grid `j` (downward). What the origin means depends on the family:

| Family | Frame of `grid` |
|---|---|
| Chessboard | The detected region, rebased so the labelled minimum is `(0, 0)` at the visual top-left. A plain chessboard has no physical origin to align to. |
| ChArUco | The board's inner-corner grid, fixed by the decoded markers. |
| PuzzleBoard | The 501 × 501 master pattern, absolute — the same corner gets the same label in any view. |
| Marker board | The board's inner-corner grid, fixed by the three circles: `0..cols` × `0..rows`. |

Labels are never negative.

### `id`

Logical corner ID, unique on the board:

| Family | `id` |
|---|---|
| Chessboard | None — corners are not individually identified. |
| ChArUco | The board's corner ID, identical to OpenCV's `aruco::CharucoBoard`. |
| PuzzleBoard | Master-pattern ID, `v * 501 + u`. |
| Marker board | `v * cols + u` in the board frame. |

### `target_position`

Position of the corner on the physical target, in the unit of the board's
`cell_size` (millimetres when `cell_size` is in mm).

| Family | When populated | Origin |
|---|---|---|
| Chessboard | Never (no physical size in `ChessboardParams`) | — |
| ChArUco | Always | The board's outer corner: inner corner `(0, 0)` is at `(cell_size, cell_size)`. |
| PuzzleBoard | Always | The master pattern's corner `(0, 0)`, so `(u * cell_size, v * cell_size)` — independent of the board's declared origin. |
| Marker board | When `board.cell_size` is set | The board's outer corner, as for ChArUco. |
| PuzzlePole | Not used — see `surface_position` / `object_position` | — |

Use `target_position` directly as the object-space point for camera
calibration, alongside `position` as the image-space point.

### `score`

The ChESS corner response (`strength`) of the corner the position came from:
raw and unnormalized, higher is stronger. It is the same quantity for every
family, comparable within one image rather than across images, and it is not a
decode or marker confidence — those live on the family's own result
(`MarkerDetection::score` for ChArUco markers, `PuzzleBoardDecodeInfo` for the
PuzzleBoard decode). A re-measured ChArUco corner keeps the score of the corner
it replaced.

---

## ChArUco-specific: `CharucoDetection`

```rust,ignore
pub struct CharucoDetection {
    pub corners:   Vec<CharucoCorner>,
    pub markers:   Vec<MarkerDetection>,
    pub alignment: GridAlignment,
    pub quality:   DetectionQuality,
}
```

### `markers`

The decoded ArUco markers, one per cell that passed decoding. Each
`MarkerDetection` carries:

- `id`: dictionary ID.
- `gc`: the marker's cell in grid coordinates.
- `rotation`: 0–3 quarter turns that align the observed bits with the
  dictionary entry.
- `hamming`: bit errors against the matched dictionary entry.
- `score`: decode score (higher is better).
- `border_score`: fraction of the border cells that read as black.
- `code`: the observed inner bits (row-major, black = 1).

### `alignment`

The integer grid transform — one of the eight square symmetries plus a
translation — that carries the detected grid's labels onto the board's. It is
not a pixel mapping; to project board points into the image, fit a homography
to the `(target_position, position)` pairs.

---

## FAQ

**Q: Why do chessboard `grid` labels not match the printed board?**

A plain chessboard carries no orientation mark, so the detector labels the
region it sees from its visual top-left. Use a ChArUco, PuzzleBoard or marker
board when labels must be board-canonical.

**Q: Can I use `target_position` directly for `solvePnP`?**

Yes. Pair each corner's `position` (image point) with its `target_position`
(object point) and pass them to `solvePnP` or your calibration solver.
