// Check, on the built package, that the board presets carry the caller's `cell_size`: it sets
// the scale of every corner's `target_position`.
//
// Usage, after `scripts/build-wasm.sh`:
//   node crates/calib-targets-wasm/tests/check-cell-size.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const pkg = new URL("../../../demo/pkg/", import.meta.url);
const wasm = await import(new URL("calib_targets_wasm.js", pkg));
wasm.initSync({ module: readFileSync(new URL("calib_targets_wasm_bg.wasm", pkg)) });

const presets = {
  default_charuco_params: (...size) => [wasm.default_charuco_params(8, 11, 0.75, "DICT_4X4_100", ...size)],
  charuco_sweep_for_board: (...size) => wasm.charuco_sweep_for_board(8, 11, 0.75, "DICT_4X4_100", ...size),
  default_puzzleboard_params: (...size) => [wasm.default_puzzleboard_params(10, 10, ...size)],
  puzzleboard_sweep_for_board: (...size) => wasm.puzzleboard_sweep_for_board(10, 10, ...size),
};
for (const [name, build] of Object.entries(presets)) {
  const sizes = (...size) => build(...size).map((params) => params.board.cell_size);
  assert.ok(sizes().length > 0, name);
  assert.ok(sizes().every((size) => size === 1), `${name}: 1 when omitted`);
  assert.ok(sizes(12.5).every((size) => size === 12.5), `${name}: the caller's cell size`);
}

console.log(`cell_size: ${Object.keys(presets).length} presets checked`);
