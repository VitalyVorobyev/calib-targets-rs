//! The ChESS corner detector's configuration, as this workspace uses it.
//!
//! [`DetectorConfig`] and its field types are `chess-corners`' own. What this
//! module adds is [`default_chess_config`], the one definition of the
//! workspace's corner settings. It lives here rather than on the facade because
//! the params struct of every board detector carries a `DetectorConfig` and must
//! be able to default it.

use serde::{de::Error, Deserialize, Deserializer};

pub use chess_corners::{
    ChessError, DetectorConfig, ImageRefiner, OnReject, OrientationMethod, SaddlePoint, SearchScale,
};

/// The corner settings that every detector of this workspace uses by default:
/// threshold `15`, full resolution, the saddle-point refiner with radius 2, and
/// the ring fit of the axes.
///
/// - **Threshold.** Far below the `60` of `chess-corners`, because a grid can
///   sort out a few false corners but cannot be built over a missing one. At `0`
///   the noise of a real image breaks up the grid instead. The value comes from a
///   sweep over the public test images
///   (`crates/calib-targets/examples/threshold_sweep.rs`).
/// - **Refiner.** Each corner is placed at the saddle point of a quadratic surface
///   fitted to the 5 × 5 pixels around it. A corner the fit rejects stays at the
///   center of mass of the detector's response
///   ([`OnReject::KeepCenterOfMass`]), so the refiner costs no corners.
///
/// Change a field where your images need it:
///
/// ```
/// use calib_targets_core::{default_chess_config, OnReject, SaddlePoint, SearchScale};
///
/// // Squares too small for the detector's ring of 5 px radius.
/// let small_squares = default_chess_config().with_scale(SearchScale::Double);
///
/// // Strongly blurred ChArUco boards: the center of mass places corners better.
/// let blurred = default_chess_config().without_refiner();
///
/// // A new refiner drops the corners it rejects unless it says otherwise.
/// let larger_patch = default_chess_config()
///     .with_refiner(SaddlePoint::new(3).with_on_reject(OnReject::KeepCenterOfMass));
/// ```
///
/// This is the default of the `chess` field of `CharucoParams`,
/// `PuzzleBoardParams`, `PuzzlePoleParams` and `MarkerBoardParams`, and of each of
/// its keys that JSON, a Python dict or a JS object leaves out. The chessboard
/// functions take the config as an argument.
pub fn default_chess_config() -> DetectorConfig {
    DetectorConfig::balanced()
        .with_threshold(15.0)
        .with_refiner(SaddlePoint::new(2).with_on_reject(OnReject::KeepCenterOfMass))
}

/// Why a board detector refuses a corner configuration.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum ChessConfigError {
    /// A value is out of its range ([`DetectorConfig::validate`]).
    #[error(transparent)]
    Invalid(#[from] ChessError),
    /// [`DetectorConfig::orientation`] is `None`. Corners without axes cannot be
    /// joined into a grid, so no image would ever give a board.
    #[error(
        "`orientation` is off, and without the axes of the corners no board can be found; \
         use \"ring_fit\", the default, or \"disk_fit\""
    )]
    NoOrientation,
}

/// Checks that a board can be found with `config`.
///
/// Workspace-internal; not part of the semver contract.
#[doc(hidden)]
pub fn check_board_chess_config(config: &DetectorConfig) -> Result<(), ChessConfigError> {
    config.validate()?;
    if config.orientation.is_none() {
        return Err(ChessConfigError::NoOrientation);
    }
    Ok(())
}

/// Reads a [`DetectorConfig`] in which an omitted key has its
/// [`default_chess_config`] value. `DetectorConfig`'s own reader takes the
/// `chess-corners` default instead.
///
/// Workspace-internal; not part of the semver contract.
#[doc(hidden)]
pub struct ChessConfigInput(DetectorConfig);

impl<'de> Deserialize<'de> for ChessConfigInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let given = serde_json::Map::deserialize(deserializer)?;
        let mut config = serde_json::to_value(default_chess_config()).map_err(D::Error::custom)?;
        for (key, value) in given {
            config[key] = value;
        }
        // Through `serde_json`, because `DetectorConfig::deserialize` is an inherent
        // function that does not explain the keys of an older version.
        serde_json::from_value(config)
            .map(Self)
            .map_err(D::Error::custom)
    }
}

impl From<ChessConfigInput> for DetectorConfig {
    fn from(input: ChessConfigInput) -> Self {
        input.0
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

/// The schema of [`DetectorConfig`] with the defaults of this workspace.
#[cfg(feature = "schemars")]
impl schemars::JsonSchema for ChessConfigInput {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        DetectorConfig::schema_name()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = DetectorConfig::json_schema(generator);
        schema.insert(
            "description".to_owned(),
            "ChESS corner detector configuration. An omitted key has its default value.".into(),
        );
        let properties = schema
            .get_mut("properties")
            .and_then(serde_json::Value::as_object_mut)
            .expect("DetectorConfig is an object");
        let defaults = serde_json::to_value(default_chess_config()).expect("a config serializes");
        for (key, property) in properties.iter_mut() {
            property["default"] = defaults[key].clone();
        }
        // The upstream text of these two names upstream's defaults.
        properties["threshold"]["description"] =
            "A corner needs a response above it. Lower it to get fainter corners, raise it to get \
             fewer false ones."
                .into();
        properties["refiner"]["description"] =
            "The image refiner that places each corner, or `null` to keep every corner at the \
             center of mass of the detector's response."
                .into();
        schema
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(json: serde_json::Value) -> Result<DetectorConfig, serde_json::Error> {
        serde_json::from_value::<ChessConfigInput>(json).map(DetectorConfig::from)
    }

    #[test]
    fn the_default_config_is_fixed() {
        // Written out, so that a change of an upstream default cannot move the
        // corners of this workspace.
        assert_eq!(
            serde_json::to_value(default_chess_config()).unwrap(),
            json!({
                "threshold": 15.0,
                "scale": "full",
                "refiner": {
                    "saddle_point": { "radius": 2, "on_reject": "keep_center_of_mass" }
                },
                "orientation": "ring_fit",
            })
        );
    }

    #[test]
    fn omitted_keys_have_their_default_chess_config_value() {
        assert_eq!(read(json!({})).unwrap(), default_chess_config());
        assert_eq!(
            read(json!({ "threshold": 30.0 })).unwrap(),
            default_chess_config().with_threshold(30.0)
        );
        assert_eq!(
            read(json!({ "refiner": null })).unwrap(),
            default_chess_config().without_refiner()
        );
        let other = DetectorConfig::thorough().with_orientation(OrientationMethod::DiskFit);
        assert_eq!(read(serde_json::to_value(other).unwrap()).unwrap(), other);
    }

    #[test]
    fn a_board_detector_needs_a_valid_config_with_orientation() {
        let config = default_chess_config();
        assert!(check_board_chess_config(&config).is_ok());
        assert!(matches!(
            check_board_chess_config(&config.with_threshold(-1.0)),
            Err(ChessConfigError::Invalid(ChessError::InvalidThreshold(_)))
        ));
        assert!(matches!(
            check_board_chess_config(&config.without_orientation()),
            Err(ChessConfigError::NoOrientation)
        ));
    }

    #[test]
    fn a_key_of_an_older_version_is_explained() {
        for (config, hint) in [
            (json!({ "upscale": { "fixed": 2 } }), "\"double\""),
            (json!({ "multiscale": "single_scale" }), "leave it out"),
            (
                json!({ "refiner": { "saddle_point": { "radius": 2, "max_offset": 1.5 } } }),
                "1.5 px",
            ),
        ] {
            let error = read(config).unwrap_err().to_string();
            assert!(error.contains(hint), "{error}");
        }
        let error = read(json!({ "no_such_key": 1 })).unwrap_err().to_string();
        assert!(error.contains("no_such_key"), "{error}");
    }
}
