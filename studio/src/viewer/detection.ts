// A detect response's corners, as what `TargetOverlay` draws, and the facts a hover or the
// corner inspector reads back out of them.
//
// Coordinates need no transform. The server reports them in the fed-image frame (post-crop,
// post-upscale: what the detector saw), which is also the frame of the PNG that
// `/api/image/{label}` serves, and calib-targets puts the centre of pixel `i` at `i`, the
// convention the stage uses too.

import { fromCalibTargets, type TargetDetection } from "@vitavision/overlays";

import type { BaselineCorner } from "../api/types";

/** The id `fromCalibTargets` gives the corner at `index` of the result. */
const CORNER_ID = /^corner-(\d+)$/;

/**
 * The corners as a `TargetDetection`.
 *
 * Every family is mapped as a chessboard: the wire carries the labelled corners (a ChArUco or
 * PuzzleBoard result adds a marker count or a decode summary, not geometry), and all the board
 * kinds draw the same lattice. A corner that has a detector id is labelled `#id`, otherwise
 * the overlay's own `i,j`.
 */
export function targetDetectionOf(corners: readonly BaselineCorner[]): TargetDetection {
  const mapped = fromCalibTargets({
    kind: "chessboard",
    detection: {
      corners: corners.map((c) => ({
        position: [c.x, c.y] as const,
        grid: { u: c.i, v: c.j },
        score: c.score,
      })),
    },
  });
  if (!corners.some((c) => c.id != null)) return mapped;
  return {
    ...mapped,
    corners: mapped.corners?.map((corner, index) => {
      const id = corners[index]?.id;
      return id == null ? corner : { ...corner, label: `#${id}` };
    }),
  };
}

/** The corner a `TargetOverlay` hit id names, or null for an id that is not one of the corners. */
export function cornerOfId(id: string, corners: readonly BaselineCorner[]): BaselineCorner | null {
  const match = CORNER_ID.exec(id);
  if (match === null) return null;
  return corners[Number(match[1])] ?? null;
}

/** The overlay id of the corner at `index`. */
export function idOfCorner(index: number): string {
  return `corner-${index}`;
}

/** One line about a corner, for the stage readout. */
export function describeCorner(c: BaselineCorner): string {
  return [
    `(i, j) = (${c.i}, ${c.j})`,
    c.id == null ? null : `id ${c.id}`,
    `x ${c.x.toFixed(2)} · y ${c.y.toFixed(2)}`,
    `score ${c.score.toFixed(1)}`,
  ]
    .filter((part) => part !== null)
    .join(" · ");
}
