use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, contents).expect("write file");
}

#[test]
fn downstream_can_name_and_configure_chess_config() {
    let dir = tempdir().expect("tempdir");
    let manifest_path = dir.path().join("Cargo.toml");
    let main_path = dir.path().join("src/main.rs");
    let crate_dir = env!("CARGO_MANIFEST_DIR");

    write_file(
        &manifest_path,
        &format!(
            r#"[package]
name = "chess_config_downstream"
version = "0.1.0"
edition = "2021"
# Pin the workspace MSRV and opt into the MSRV-aware resolver so this
# generated crate resolves the dependency versions a downstream consumer at
# our stated MSRV would get. Without it the resolver picks the newest cached
# version of every transitive dep, and a dep that raises its own rust-version
# breaks this test for reasons unrelated to our API.
rust-version = "1.91"
resolver = "3"

[dependencies]
calib-targets = {{ path = '{crate_dir}' }}
chess-corners = "2.0"
"#
        ),
    );

    write_file(
        &main_path,
        r#"use calib_targets::detect::{self, DetectorConfig, OnRefinerReject, OrientationMethod};
// Advanced ChESS tuning types come from `chess-corners` directly.
use chess_corners::{DetectionStrategy, ImageRefiner, SaddlePointConfig, UpscaleConfig};

fn main() {
    // `DetectorConfig` is `#[non_exhaustive]` (re-exported from
    // `chess-corners`), so downstream crates must seed it via a preset and
    // mutate the fields they care about; struct literal syntax is
    // intentionally forbidden.
    let _named_default: DetectorConfig = detect::default_chess_config();
    let mut saddle_point = SaddlePointConfig::default();
    saddle_point.radius = 3;
    let cfg = DetectorConfig::chess()
        .with_threshold(15.0)
        .with_upscale(UpscaleConfig::fixed(2))
        .with_chess(|c| c.on_refiner_reject = OnRefinerReject::KeepCenterOfMass)
        .with_refiner(ImageRefiner::SaddlePoint(saddle_point))
        .with_orientation_method(OrientationMethod::DiskFit);
    assert!(matches!(cfg.strategy, DetectionStrategy::Chess(_)));

    let pixels = vec![0u8; 16 * 16];
    let img = detect::gray_view_from_slice(16, 16, &pixels).expect("valid gray view");
    let _ = detect::detect_corners(&img, &cfg);
}
"#,
    );

    let output = Command::new("cargo")
        .arg("check")
        .arg("--offline")
        .arg("--manifest-path")
        .arg(&manifest_path)
        .env("CARGO_TARGET_DIR", dir.path().join("target"))
        .output()
        .expect("run cargo check");

    assert!(
        output.status.success(),
        "cargo check failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
