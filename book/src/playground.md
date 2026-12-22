# Interactive Playground

The [calib-targets lab on vitavision.dev](https://vitavision.dev/labs/calib-targets/)
runs the detectors in your browser via WebAssembly. Its workbench buttons open
an editor with a detector and a matching sample image selected; run it there, or
on your own image. To make printable or screen targets, use the
[target generator](https://vitavision.dev/tools/target-generator/).

## Using the WASM package

The npm package is
[`@vitavision/calib-targets`](https://www.npmjs.com/package/@vitavision/calib-targets):

```bash
npm install @vitavision/calib-targets
```

```typescript
import init, {
  default_chess_config,
  default_chessboard_params,
  detect_chessboard,
  rgba_to_gray,
} from "@vitavision/calib-targets";

await init();
const gray = rgba_to_gray(rgba, width, height);
const result = detect_chessboard(
  width, height, gray,
  default_chess_config(),
  default_chessboard_params(),
);
```

The full TypeScript surface — `default_*_params(...)`,
`*_sweep_*(...)`, `render_*_png(...)`, and `list_aruco_dictionaries()` —
is documented in the package README and ships as `.d.ts` declarations
alongside the WASM module.

## Running the development app

The repository's `demo/` directory is an app for development and testing:

```bash
scripts/build-wasm.sh                       # populates demo/pkg/
cd demo && bun install && bun run dev       # http://localhost:5173
```
