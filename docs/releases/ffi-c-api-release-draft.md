# calib-targets 0.18.1

The WebAssembly package's ChArUco and PuzzleBoard presets take the caller's
cell size, so a sweep reports target positions in the caller's units. The Rust,
Python and C APIs and their detection results are unchanged from 0.18.0; see the
[workspace changelog](https://github.com/VitalyVorobyev/calib-targets-rs/blob/main/CHANGELOG.md#0181).

## Native C API archives

Prebuilt `calib-targets-ffi` archives for Linux, macOS and Windows: the shared
library, the generated `calib_targets_ffi.h`, the header-only C++ wrapper
`calib_targets_ffi.hpp`, and a CMake package you can point `find_package` at.

Consumption walkthrough:
[`docs/ffi/cmake-consumer-quickstart.md`](../ffi/cmake-consumer-quickstart.md).

The C ABI carries **its own version**, independent of the Rust workspace,
because it evolves on a different cadence. The archive filename is the ABI
version, not the workspace version.

## ABI 6.0.4

Workspace 0.18.1 ships the 6.0.4 native ABI, as 0.18.0 did, with no type,
layout or symbol change since 6.0.0: a caller built against 6.0.0–6.0.3 links
and runs unchanged. A caller
built against 5.x or earlier must relink and rebuild every caller-allocated
array, because several structs differ in size. Older ABI history is in
[`CHANGELOG.md`](../../CHANGELOG.md) and the
[0.16 migration guide](../migrations/0.16.0.md).

## Verifying an archive

Every archive is built and smoke-tested in CI by the native consumer, CMake
consumer, and release-archive tests before upload. `ct_version_string()`
returns the ABI version the library was built as.
