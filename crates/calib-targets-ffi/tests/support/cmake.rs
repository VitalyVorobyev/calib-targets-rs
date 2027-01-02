use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::native_support::{dylib_env_var, prepend_search_path};
use crate::support::{exe_suffix, run_command};

pub fn cmake_config_for_profile(profile: &str) -> &'static str {
    match profile {
        "release" => "Release",
        _ => "Debug",
    }
}

pub fn cmake_executable_path(build_dir: &Path, name: &str, profile: &str) -> PathBuf {
    let executable_name = format!("{name}{}", exe_suffix());
    let config_path = build_dir
        .join(cmake_config_for_profile(profile))
        .join(&executable_name);
    if config_path.exists() {
        return config_path;
    }

    build_dir.join(executable_name)
}

pub fn configure_cmake_example(
    cmake: &str,
    example_dir: &Path,
    build_dir: &Path,
    package_prefix: &Path,
    profile: &str,
) {
    run_command(
        Command::new(cmake)
            .arg("-S")
            .arg(example_dir)
            .arg("-B")
            .arg(build_dir)
            .arg(format!("-DCMAKE_PREFIX_PATH={}", package_prefix.display()))
            .arg(format!(
                "-DCMAKE_BUILD_TYPE={}",
                cmake_config_for_profile(profile)
            )),
        "configure CMake consumer example",
    );
}

pub fn build_cmake_example(cmake: &str, build_dir: &Path, profile: &str, context: &str) {
    run_command(
        Command::new(cmake)
            .arg("--build")
            .arg(build_dir)
            .arg("--config")
            .arg(cmake_config_for_profile(profile)),
        context,
    );
}

/// Runs a consumer built against the package in `package_prefix` as a user would:
/// first where CMake found the package, then with the package moved to another
/// folder and the library search path pointing there.
pub fn run_cmake_consumer(executable: &Path, image: &Path, package_prefix: &Path, context: &str) {
    let mut command = Command::new(executable);
    command.arg(image);
    // Cargo sets these for a test, and they can point to another build.
    for var in [
        "LD_LIBRARY_PATH",
        "DYLD_LIBRARY_PATH",
        "DYLD_FALLBACK_LIBRARY_PATH",
    ] {
        command.env_remove(var);
    }
    let search = |prefix: &Path| prepend_search_path(dylib_env_var(), &prefix.join("lib"));
    if cfg!(windows) {
        // Windows has no rpath; the quickstart says to extend `PATH`.
        command.env(dylib_env_var(), search(package_prefix));
    }
    run_command(&mut command, context);

    let moved = package_prefix.with_file_name("moved-package");
    fs::rename(package_prefix, &moved).expect("move the package");
    command.env(dylib_env_var(), search(&moved));
    run_command(&mut command, &format!("{context}, with the package moved"));
}
