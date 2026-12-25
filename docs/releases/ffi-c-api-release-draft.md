# calib-targets 0.18.2

Corner detection moves to `chess-corners` 2.2, several times faster in the
Python wheels, the native archives and default Cargo builds. Detection results
of the default configuration are unchanged; see the
[workspace changelog](https://github.com/VitalyVorobyev/calib-targets-rs/blob/main/CHANGELOG.md#0182--2026-12-25).

## Native C API archives

Prebuilt `calib-targets-ffi` archives for Linux, macOS and Windows: the shared
library, the generated `calib_targets_ffi.h`, the header-only C++ wrapper
`calib_targets_ffi.hpp`, and a CMake package you can point `find_package` at.

Consumption walkthrough:
[`docs/ffi/cmake-consumer-quickstart.md`](../ffi/cmake-consumer-quickstart.md).

The C ABI carries **its own version**, independent of the Rust workspace,
because it evolves on a different cadence. The archive filename is the ABI
version, not the workspace version.

## ABI 6.0.5

Workspace 0.18.2 ships the 6.0.5 native ABI, with no type, layout or symbol
change since 6.0.0: a caller built against 6.0.0–6.0.4 links and runs
unchanged. Results change only with the pyramid,
the upscale stage or the saddle-point refiner. A caller
built against 5.x or earlier must relink and rebuild every caller-allocated
array, because several structs differ in size. Older ABI history is in
[`CHANGELOG.md`](../../CHANGELOG.md) and the
[0.16 migration guide](../migrations/0.16.0.md).

## Verifying an archive

Every archive is built and smoke-tested in CI by the native consumer, CMake
consumer, and release-archive tests before upload. `ct_version_string()`
returns the ABI version the library was built as.
