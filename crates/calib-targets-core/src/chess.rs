//! ChESS detector configuration types surfaced by the workspace's own API.
//!
//! Re-exports only the `chess-corners` facade types the workspace's public
//! API legitimately exposes: [`DetectorConfig`], the high-level ChESS config
//! object callers construct, and the types of the top-level fields callers
//! routinely set on it — [`OrientationMethod`], [`ImageRefiner`] (the
//! saddle-point refiner) with [`OnRefinerReject`], and the deprecated
//! [`Uncertainty`] / [`NoiseLevel`] (the opt-in position covariance). They are
//! part of `DetectorConfig`'s shape, so naming them adds no contract.
//!
//! Advanced ChESS tuning types (`ChessConfig`, `RadonConfig`,
//! `SaddlePointConfig`, …) are intentionally *not* re-exported here —
//! re-exporting the whole upstream surface would freeze `chess-corners`'s API
//! into this crate's semver contract. Callers needing those types depend on
//! the `chess-corners` crate directly, where they belong.
//!
//! This module also owns [`default_chess_config`], the single definition of
//! the workspace's corner front-end settings. It lives here rather than on
//! the facade because every detector's params struct carries a
//! `DetectorConfig` and must be able to default it without depending on the
//! facade (which would be a dependency cycle).
//!
//! Workspace-only preprocessing (the optional same-size Gaussian pre-blur)
//! is exposed as a standalone helper at the facade level
//! (`calib_targets::preprocess`); detection entry points operate on the
//! image as supplied so the library no longer conflates preprocessing
//! with detection.

use chess_corners::{DetectionStrategy, MultiscaleConfig, SaddlePointConfig, UpscaleConfig};
use serde::{Deserialize, Deserializer};

pub use chess_corners::{DetectorConfig, ImageRefiner, OnRefinerReject, OrientationMethod};
#[allow(deprecated, reason = "callers still get the warning")]
pub use chess_corners::{NoiseLevel, Uncertainty};

/// The workspace's ChESS acceptance threshold.
///
/// Kept as a named constant so the value has exactly one definition and the
/// test that guards it against upstream drift can name it.
const WORKSPACE_CHESS_THRESHOLD: f32 = 15.0;

/// Half-size of the saddle-point refiner's fit window, in pixels (5 × 5).
///
/// Set explicitly, so a change of the upstream default does not move the
/// workspace's corners.
const WORKSPACE_SADDLE_POINT_RADIUS: i32 = 2;

/// Reasonable default settings for the `chess-corners` ChESS detector.
///
/// Built on top of [`DetectorConfig::chess`] but overrides the acceptance
/// threshold to `15.0`. Since `chess-corners` 1.0 the threshold is a single
/// `f32` that the ChESS strategy reads as an absolute floor on the raw
/// response; the paper-faithful contract is `0.0`, which is correct in
/// principle (any strictly positive ChESS response is a corner candidate) but
/// produces hundreds of weak responses on real-world images. The
/// topological grid pipeline is sensitive to that noise floor: on
/// `testdata/puzzleboard_reference/example3.png`, threshold `0.0` produces
/// zero labelled corners while `15.0` recovers the full 30-corner component;
/// on `testdata/small0.png` the labelled count rises from 78 to 129; and on
/// the `02-topo-grid/` synthetic suite the topological pipeline only clears
/// every recall gate at `≥ 15.0`. The cutoff was chosen by sweeping the
/// public testdata regression set; see
/// `crates/calib-targets/examples/threshold_sweep.rs`.
///
/// Note this is *lower* than upstream's own 1.0 default of `30.0`. That is
/// deliberate and unchanged in substance: the workspace has always overridden
/// the upstream default, and the ChESS response scale did not change in 1.0,
/// so `15.0` keeps producing exactly the corner set it did under 0.11.
///
/// **Localizer: the saddle-point refiner.** Each corner is placed by fitting
/// a quadratic surface to the 5 × 5 image patch around the response peak
/// ([`ImageRefiner::SaddlePoint`], radius 2) and taking its saddle. A corner
/// the fit rejects keeps the position ChESS itself gives it, the center of
/// mass of the response ([`OnRefinerReject::KeepCenterOfMass`]), so the
/// refiner costs no corners.
///
/// The fit follows the image rather than the response map, which a board
/// rotated a few degrees or a marker near the corner pulls aside. On rendered
/// boards with known corners the median error is four to five times lower
/// than with the center of mass, for every target; on real images the error is
/// clearly lower on sharp images and slightly higher on strongly blurred
/// ChArUco boards.
///
/// Go back to the center of mass when your images are strongly blurred
/// ChArUco boards, or to reproduce earlier results:
/// `default_chess_config().without_refiner()`.
///
/// Every other field has its [`DetectorConfig::chess`] value — including the
/// position-uncertainty tier, which is `Uncertainty::Off`: corners carry no
/// position covariance. The covariance is deprecated, because it does not tell
/// accurate corners from inaccurate ones on real images; to weight corners, use
/// one constant for all of them.
///
/// This is the default value of the `chess` field carried by the
/// compound-target params structs — `CharucoParams`, `PuzzleBoardParams`, and
/// `MarkerBoardParams` — whose facade image entry points own their corner pass;
/// override the front-end by replacing `params.chess`. The plain chessboard
/// path is the deliberate exception: `detect_chessboard(img, &chess_cfg,
/// &params)` takes the corner config as an explicit argument alongside
/// `ChessboardParams`, because the chessboard detector is a reusable
/// corner-cloud consumer rather than a whole-image pipeline. Either way, a
/// coarse-to-fine pyramid via `MultiscaleConfig::Pyramid` or a pre-pipeline
/// `UpscaleConfig::Fixed` for low-resolution boards is a matter of replacing
/// this config where the entry point reads it.
///
/// Callers wanting the raw upstream behaviour can construct
/// [`DetectorConfig::chess`] directly.
pub fn default_chess_config() -> DetectorConfig {
    let mut saddle_point = SaddlePointConfig::default();
    saddle_point.radius = WORKSPACE_SADDLE_POINT_RADIUS;
    DetectorConfig::chess()
        .with_threshold(WORKSPACE_CHESS_THRESHOLD)
        .with_refiner(ImageRefiner::SaddlePoint(saddle_point))
        .with_chess(|c| c.on_refiner_reject = OnRefinerReject::KeepCenterOfMass)
}

/// A [`DetectorConfig`] read from JSON, a Python dict or a JS object, where an
/// omitted key has its [`DetectorConfig::chess`] value, not its
/// [`default_chess_config`] one: in particular, an omitted `refiner` is none.
///
/// `DetectorConfig` itself fills omitted keys from `DetectorConfig::default()`,
/// which since `chess-corners` 2.2 sets a saddle-point refiner that drops the
/// corners it rejects. Every place this workspace reads a corner config goes
/// through this type instead, so a partial config keeps its meaning.
///
/// Workspace-internal; not part of the semver contract.
#[doc(hidden)]
#[allow(deprecated, reason = "reads every key `DetectorConfig` has")]
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ChessConfigInput {
    strategy: DetectionStrategy,
    threshold: f32,
    detection: chess_corners::DetectionParams,
    multiscale: MultiscaleConfig,
    upscale: UpscaleConfig,
    refiner: Option<ImageRefiner>,
    orientation_method: Option<OrientationMethod>,
    merge_radius: f32,
    uncertainty: Uncertainty,
}

#[allow(deprecated, reason = "reads every key `DetectorConfig` has")]
impl Default for ChessConfigInput {
    fn default() -> Self {
        let base = DetectorConfig::chess();
        Self {
            strategy: base.strategy,
            threshold: base.threshold,
            detection: base.detection,
            multiscale: base.multiscale,
            upscale: base.upscale,
            refiner: base.refiner,
            orientation_method: base.orientation_method,
            merge_radius: base.merge_radius,
            uncertainty: base.uncertainty,
        }
    }
}

#[allow(deprecated, reason = "reads every key `DetectorConfig` has")]
impl From<ChessConfigInput> for DetectorConfig {
    fn from(input: ChessConfigInput) -> Self {
        let mut cfg = DetectorConfig::chess();
        cfg.strategy = input.strategy;
        cfg.threshold = input.threshold;
        cfg.detection = input.detection;
        cfg.multiscale = input.multiscale;
        cfg.upscale = input.upscale;
        cfg.refiner = input.refiner;
        cfg.orientation_method = input.orientation_method;
        cfg.merge_radius = input.merge_radius;
        cfg.uncertainty = input.uncertainty;
        cfg
    }
}

impl ChessConfigInput {
    /// `#[serde(deserialize_with)]` function for a `DetectorConfig` field.
    pub fn deserialize_config<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<DetectorConfig, D::Error> {
        Self::deserialize(deserializer).map(DetectorConfig::from)
    }
}

/// The schema of [`DetectorConfig`] with this type's default for every key:
/// what an omitted key reads as, not what `DetectorConfig::default()` holds.
#[cfg(feature = "schemars")]
impl schemars::JsonSchema for ChessConfigInput {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        DetectorConfig::schema_name()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = DetectorConfig::json_schema(generator);
        schema.insert(
            "description".to_owned(),
            "ChESS corner detector configuration. An omitted key has the value of the \
             single-scale ChESS preset; in particular an omitted `refiner` is none. A key \
             marked deprecated goes away with chess-corners 3.0."
                .into(),
        );
        let properties = schema
            .get_mut("properties")
            .and_then(serde_json::Value::as_object_mut)
            .expect("DetectorConfig is an object");
        let omitted = serde_json::to_value(DetectorConfig::from(Self::default()))
            .expect("a config serializes");
        for (key, property) in properties.iter_mut() {
            property["default"] = omitted[key].clone();
        }
        // Upstream's text names its own default.
        properties["threshold"]["description"] =
            "Detector acceptance threshold (`>= 0`). ChESS reads it as an absolute floor on \
             its raw response; raise it against texture, lower it for faint corners. Radon \
             reads it as a fraction in `[0.0, 1.0]` of the strongest response in the image."
                .into();
        properties["refiner"]["description"] =
            "Image-refinement stage, or `null` (the default) to keep the detector's own \
             subpixel localizer: ChESS's center of mass, Radon's peak fit."
                .into();
        schema
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(json: serde_json::Value) -> Result<DetectorConfig, serde_json::Error> {
        serde_json::from_value::<ChessConfigInput>(json).map(DetectorConfig::from)
    }

    #[test]
    fn omitted_config_keys_have_the_chess_preset_values() {
        assert_eq!(
            read(serde_json::json!({})).unwrap(),
            DetectorConfig::chess()
        );
        let partial = read(serde_json::json!({"threshold": 15.0})).unwrap();
        assert_eq!(partial, DetectorConfig::chess().with_threshold(15.0));
        assert_eq!(partial.refiner, None);
        assert!(read(serde_json::json!({"no_such_key": 1})).is_err());
    }

    #[test]
    #[allow(deprecated, reason = "reads every key `DetectorConfig` has")]
    fn config_input_reads_every_upstream_key() {
        // Every value differs from the preset's, so a key `ChessConfigInput`
        // did not carry over would show; one it did not know would be an error.
        let cfg = DetectorConfig::radon()
            .with_threshold(0.25)
            .with_detection(|d| {
                d.nms_radius += 1;
                d.min_cluster_size += 1;
            })
            .with_multiscale(MultiscaleConfig::pyramid(2, 64, 5))
            .with_upscale(UpscaleConfig::fixed(2))
            .with_refiner(ImageRefiner::saddle_point())
            .without_orientation()
            .with_merge_radius(1.5)
            .with_uncertainty(Uncertainty::Propagated {
                noise: NoiseLevel::Known(2.0),
            });
        let json = serde_json::to_value(cfg).unwrap();
        let preset = serde_json::to_value(DetectorConfig::chess()).unwrap();
        for (key, value) in json.as_object().unwrap() {
            assert_ne!(value, &preset[key], "`{key}` is not exercised");
        }
        assert_eq!(read(json).unwrap(), cfg);
        for cfg in [default_chess_config(), DetectorConfig::chess()] {
            assert_eq!(read(serde_json::to_value(cfg).unwrap()).unwrap(), cfg);
        }
    }

    #[test]
    #[allow(deprecated, reason = "compares every `DetectorConfig` field")]
    fn default_chess_config_overrides_threshold() {
        // Workspace default deliberately overrides the upstream contract
        // (`threshold = 0.0`, "every strictly-positive response is a corner")
        // with a small noise-floor cutoff tuned on the public testdata
        // regression sweep — see the rustdoc on `default_chess_config`.
        let cfg = default_chess_config();
        assert_eq!(cfg.threshold, WORKSPACE_CHESS_THRESHOLD);

        // Guard the override against an upstream default drifting into it:
        // chess-corners 1.0 raised its own ChESS default from 0.0 to 30.0, so
        // an assertion of the form `cfg.threshold != DetectorConfig::chess()`
        // is the part that actually has teeth.
        assert_ne!(
            cfg.threshold,
            DetectorConfig::chess().threshold,
            "workspace default must stay an explicit override, not silently \
             inherit whatever upstream picks"
        );

        // Strategy must still be the ChESS kernel pipeline (not Radon),
        // and the multiscale / upscale top-level fields must match the
        // single-scale ChESS preset.
        assert!(matches!(cfg.strategy, DetectionStrategy::Chess(_)));
        let baseline = DetectorConfig::chess();
        assert_eq!(cfg.multiscale, baseline.multiscale);
        assert_eq!(cfg.upscale, baseline.upscale);
        assert_eq!(cfg.merge_radius, baseline.merge_radius);
        assert_eq!(cfg.orientation_method, baseline.orientation_method);

        // The shared detection knobs (`nms_radius` / `min_cluster_size` moved
        // here from the per-strategy config in 1.0) stay at upstream defaults.
        assert_eq!(cfg.detection, baseline.detection);

        // The position-uncertainty tier stays at the preset's value too: no
        // covariance.
        assert_eq!(cfg.uncertainty, baseline.uncertainty);
        assert_eq!(cfg.uncertainty, chess_corners::Uncertainty::Off);

        // The nested ChESS strategy fields stay at upstream defaults, except
        // that a corner the image refiner rejects keeps its center-of-mass
        // position.
        let DetectionStrategy::Chess(chess) = cfg.strategy else {
            unreachable!("matched above");
        };
        let DetectionStrategy::Chess(chess_baseline) = baseline.strategy else {
            unreachable!("baseline preset is ChESS");
        };
        assert_eq!(chess.ring, chess_baseline.ring);
        assert_eq!(chess.center_of_mass, chess_baseline.center_of_mass);
        assert_eq!(chess.on_refiner_reject, OnRefinerReject::KeepCenterOfMass);
    }

    #[test]
    fn default_chess_config_refines_at_the_saddle_point_with_radius_2() {
        let cfg = default_chess_config();
        let Some(ImageRefiner::SaddlePoint(saddle)) = cfg.refiner else {
            panic!("expected the saddle-point refiner, got {:?}", cfg.refiner);
        };
        assert_eq!(saddle.radius, 2);
        // The documented way back.
        let without = cfg.without_refiner();
        assert_eq!(without.refiner, None);
        assert_eq!(without.with_refiner(ImageRefiner::SaddlePoint(saddle)), cfg);
    }
}
