// Smoke test of the built package: SIMD is in, a miss is `null`, a misuse throws an `Error`.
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
  assert.deepEqual(miss(run(blank, chess)), miss(null), `${name}: a miss`);
  for (const [pixels, config] of [[blank, badChess], [blank.subarray(1), chess]]) {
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

console.log("smoke: SIMD, misses and errors checked");
