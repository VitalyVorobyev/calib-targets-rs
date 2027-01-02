// Smoke test of the built package: SIMD is in, a miss is `null`, a misuse throws an `Error`,
// `undefined` counts as omitted.
//
// Usage, after `scripts/build-wasm.sh`:
//   node crates/calib-targets-wasm/tests/smoke.mjs [pkg-dir]
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const pkg = path.resolve(process.argv[2] ?? path.join(here, "../../../demo/pkg"));
const wasm = await import(pathToFileURL(path.join(pkg, "calib_targets_wasm.js")));
const module = readFileSync(path.join(pkg, "calib_targets_wasm_bg.wasm"));

/** Whether a function of the module has a local variable of the vector type. */
function usesSimd(module) {
  let at = 8; // behind the magic number and the version
  const number = () => {
    let value = 0;
    for (let unit = 1; ; unit *= 128) {
      const byte = module[at++];
      value += (byte & 127) * unit;
      if (byte < 128) return value;
    }
  };
  while (at < module.length) {
    const section = module[at++];
    const size = number();
    if (section !== 10) {
      at += size;
      continue;
    }
    // The code section: for each function its size, its groups of locals as
    // (count, type), and its instructions.
    for (let functions = number(); functions > 0; functions--) {
      const bodySize = number();
      const end = at + bodySize;
      for (let groups = number(); groups > 0; groups--) {
        number();
        if (module[at++] === 0x7b) return true; // v128
      }
      at = end;
    }
  }
  return false;
}

// Without SIMD the package is slower and otherwise the same, so no other test notices.
assert.ok(
  usesSimd(module),
  "the module has no SIMD: was RUSTFLAGS set? It replaces the flags in .cargo/config.toml",
);

wasm.initSync({ module });

const [width, height] = [320, 240];
const blank = new Uint8Array(width * height).fill(128);
const chess = wasm.default_chess_config();
const badChess = { ...chess, threshold: -1 };
const chessboard = wasm.default_chessboard_params();
const targets = {
  charuco: wasm.default_charuco_params(5, 7, 0.75, "DICT_4X4_50"),
  marker_board: wasm.default_marker_board_params(),
  puzzleboard: wasm.default_puzzleboard_params(10, 10),
  puzzlepole: wasm.default_puzzlepole_params(24, 12, 20),
};

/** `run(pixels, chess)` calls one function; `miss` is its result on a blank image. */
function check(name, miss, run) {
  for (const config of [chess, null, undefined]) {
    assert.deepEqual(miss(run(blank, config)), miss(null), `${name}: a miss`);
  }
  const misuses = [[blank, badChess], [blank.subarray(1), chess]];
  // Corners alone do not need axes, a board does.
  if (name !== "detect_corners") misuses.push([blank, { ...chess, orientation: null }]);
  for (const [pixels, config] of misuses) {
    assert.throws(() => run(pixels, config), (e) => e instanceof Error, `${name}: a misuse`);
  }
}
const same = (result) => result;
const list = (result) => result ?? [];
const result = (diagnosis) => (diagnosis === null ? null : diagnosis.result);

check("detect_corners", list, (px, cfg) => wasm.detect_corners(width, height, px, cfg));
check("detect_chessboard_all", list, (px, cfg) =>
  wasm.detect_chessboard_all(width, height, px, cfg, chessboard));
check("detect_chessboard", same, (px, cfg) =>
  wasm.detect_chessboard(width, height, px, cfg, chessboard));
check("detect_chessboard_best", same, (px, cfg) =>
  wasm.detect_chessboard_best(width, height, px, cfg, [chessboard]));
for (const [target, params] of Object.entries(targets)) {
  const call = (name) => wasm[name] ?? assert.fail(`${name} is missing`);
  check(`detect_${target}`, same, (px, cfg) =>
    call(`detect_${target}`)(width, height, px, cfg, params));
  check(`detect_${target}_with_corners`, same, (px, cfg) =>
    call(`detect_${target}_with_corners`)(width, height, px, [], { ...params, chess: cfg }));
  check(`detect_${target}_best`, same, (px, cfg) =>
    call(`detect_${target}_best`)(width, height, px, [{ ...params, chess: cfg }]));
  check(`diagnose_${target}`, result, (px, cfg) =>
    call(`diagnose_${target}`)(width, height, px, cfg, params));
  check(`diagnose_${target}_with_corners`, result, (px, cfg) =>
    call(`diagnose_${target}_with_corners`)(width, height, px, [], { ...params, chess: cfg }));
}

// A chessboard of 9 x 7 squares of 30 px, on which a config can be seen to work.
const board = blank.map((_, at) => {
  const [i, j] = [(at % width) - 25, Math.floor(at / width) - 15].map((v) => Math.floor(v / 30));
  return i >= 0 && i < 9 && j >= 0 && j < 7 && (i + j) % 2 === 0 ? 20 : 230;
});
const find = (cfg) =>
  wasm.detect_chessboard(width, height, board, cfg, chessboard);
const corners = (cfg) => wasm.detect_corners(width, height, board, cfg);
assert.equal(find(chess).corners.length, 48);
assert.ok(corners({ ...chess, orientation: null }).length >= 48, "corners without axes");

const other = {
  threshold: 40,
  scale: "double",
  refiner: { saddle_point: { radius: 3, on_reject: "keep_center_of_mass" } },
  orientation: "disk_fit",
};
assert.deepEqual(Object.keys(other).sort(), Object.keys(chess).sort(), "every key is tested");
const bareRefiner = { saddle_point: { radius: 3, on_reject: undefined } };
for (const [set, omitted] of [
  ...Object.keys(other).map((key) => {
    const { [key]: _, ...rest } = other;
    return [{ ...other, [key]: undefined }, rest];
  }),
  [{ refiner: bareRefiner }, { refiner: { saddle_point: { radius: 3 } } }],
]) {
  assert.deepEqual(corners(set), corners(omitted), "undefined counts as omitted");
  assert.deepEqual(find(set), find(omitted));
  assert.ok(find(set));
}
for (const nothing of [null, undefined]) {
  assert.deepEqual(corners(nothing), corners(chess), `${nothing} means the default`);
  assert.deepEqual(find(nothing), find(chess));
}

console.log("smoke: SIMD, misses, errors and omitted keys checked");
