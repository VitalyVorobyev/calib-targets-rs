# calib-targets 0.20.0

Moves to `chess-corners` 3.0. Detection results of the default configuration are
unchanged, except for a few re-detected ChArUco corners. The corner config has four
settings, and corners no longer carry a position covariance. See the
[migration guide](https://github.com/VitalyVorobyev/calib-targets-rs/blob/main/docs/migrations/0.20.0.md#c-abi-700).

## Native C API archives

Prebuilt `calib-targets-ffi` archives for Linux, macOS and Windows: the shared
library, the generated `calib_targets_ffi.h`, the header-only C++ wrapper
`calib_targets_ffi.hpp`, and a CMake package you can point `find_package` at.

Consumption walkthrough:
[`docs/ffi/cmake-consumer-quickstart.md`](../ffi/cmake-consumer-quickstart.md).

The C ABI carries **its own version**, independent of the Rust workspace,
because it evolves on a different cadence. The archive filename is the ABI
version, not the workspace version.

## ABI 7.0.0

`ct_chess_config_t`, the corner structs and `ct_detection_quality_t` are smaller, and
`ct_chess_config_init_default` is new. Every caller must be rebuilt against the new
header. Older ABI history is in [`CHANGELOG.md`](../../CHANGELOG.md) and the
[0.16 migration guide](../migrations/0.16.0.md).

## Verifying an archive

Every archive is built and smoke-tested in CI by the native consumer, CMake
consumer, and release-archive tests before upload. `ct_version_string()`
returns the ABI version the library was built as.
