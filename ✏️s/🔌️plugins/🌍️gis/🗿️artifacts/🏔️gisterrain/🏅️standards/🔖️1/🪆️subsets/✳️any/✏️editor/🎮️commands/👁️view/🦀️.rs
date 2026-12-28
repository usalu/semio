//! 👁️ Settings commands for the current GIS Terrain window.

use crate::standards::v1::subsets::any::schema::mutations::GisTerrainMutation;
use crate::GisTerrainSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️SetCamera
pub mod set_camera {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "camera")]
    pub struct SetCamera {
        pub camera_json: String,
    }

    pub fn handle(_payload: &SetCamera, _doc: &ArtifactView<'_, GisTerrainSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️SetCamera

pub mod configure_terrain_display {
    use super::*;
    use crate::editor::gis3d::modes::view::windows::terrain::config::{missing_window, TerrainDisplaySettings};
    use semio_framework_surface::terrain::display::{catalog, TerrainDisplayLabel};
    use semio_framework_value::DslValue;
    use semio_plugin::{ActionArgDef, ActionArgOption, ArgSchema, FaultCode, FaultOrigin};
    use semio_ui_locale::LocalizedLabel;
    const INVALID: &str = "gis.terrain.display.settings-invalid";

    /// 🖥️ An absent field keeps the addressed window's current choice.
    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
    #[value(rename_all = "camelCase", deny_unknown_fields)]
    #[dsl(keyword = "configure-terrain-display")]
    pub struct ConfigureTerrainDisplay {
        pub mode: Option<String>,
        pub ramp: Option<String>,
        pub sun_azimuth_degrees: Option<u32>,
        pub sun_altitude_degrees: Option<u32>,
    }

    impl ConfigureTerrainDisplay {
        pub fn from_action(args: Option<&DslValue>) -> Result<Self, Fault> {
            let read = |key: &str| args.and_then(|args| args.get(key)).filter(|value| !matches!(value, DslValue::Null))
                .map(|value| value.as_str().map(str::to_owned).ok_or_else(invalid)).transpose();
            let degrees = |key: &str| args.and_then(|args| args.get(key)).filter(|value| !matches!(value, DslValue::Null))
                .map(|value| value.as_f64().filter(|value| value.fract() == 0.0 && (0.0..=360.0).contains(value)).map(|value| value as u32).ok_or_else(invalid)).transpose();
            let payload = Self { mode: read("mode")?, ramp: read("ramp")?, sun_azimuth_degrees: degrees("sunAzimuthDegrees")?, sun_altitude_degrees: degrees("sunAltitudeDegrees")? };
            payload.apply(TerrainDisplaySettings::default())?;
            Ok(payload)
        }

        pub fn apply(&self, current: TerrainDisplaySettings) -> Result<TerrainDisplaySettings, Fault> {
            TerrainDisplaySettings {
                mode: self.mode.clone().unwrap_or(current.mode),
                ramp: self.ramp.clone().unwrap_or(current.ramp),
                sun_azimuth_degrees: self.sun_azimuth_degrees.unwrap_or(current.sun_azimuth_degrees),
                sun_altitude_degrees: self.sun_altitude_degrees.unwrap_or(current.sun_altitude_degrees),
            }
                .validate().map_err(|_| invalid())
        }
    }

    fn option(id: &str, label: &TerrainDisplayLabel) -> ActionArgOption {
        ActionArgOption::new(id, LocalizedLabel::native(&label.en, &label.de))
    }

    pub fn action_arguments() -> Vec<ActionArgDef> {
        vec![
            ActionArgDef::select("mode", LocalizedLabel::native("Display", "Darstellung"), catalog().modes.iter().map(|mode| option(&mode.id, &mode.label)).collect()),
            ActionArgDef::select("ramp", LocalizedLabel::native("Colour Ramp", "Farbverlauf"), catalog().ramps.iter().map(|ramp| option(&ramp.id, &ramp.label)).collect()),
            ActionArgDef::with_schema("sunAzimuthDegrees", LocalizedLabel::native("Sun Azimuth (°)", "Sonnenazimut (°)"), ArgSchema::number(Some(0.0), Some(360.0), Some(1.0), true)),
            ActionArgDef::with_schema("sunAltitudeDegrees", LocalizedLabel::native("Sun Altitude (°)", "Sonnenhöhe (°)"), ArgSchema::number(Some(0.0), Some(90.0), Some(1.0), true)),
        ]
    }

    pub fn fault_notices() -> [(&'static str, LocalizedLabel); 1] {
        [(INVALID, LocalizedLabel::native("Choose a listed display and colour ramp, a sun azimuth from 0° to 360° and an altitude from 0° to 90°.", "Wähle eine aufgeführte Darstellung und einen aufgeführten Farbverlauf, einen Sonnenazimut von 0° bis 360° und eine Sonnenhöhe von 0° bis 90°."))]
    }

    fn invalid() -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new(INVALID), "Choose a listed display and colour ramp and a sun within range.")
    }

    pub fn handle(_payload: &ConfigureTerrainDisplay, _doc: &ArtifactView<'_, GisTerrainSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
        Err(missing_window())
    }
}

/// 🔭️ Resets the addressed window's camera so it frames the whole terrain again.
pub mod fit_terrain_view {
    use super::*;
    use crate::editor::gis3d::modes::view::windows::terrain::config::missing_window;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "fit-terrain-view")]
    pub struct FitTerrainView {}

    pub fn handle(_payload: &FitTerrainView, _doc: &ArtifactView<'_, GisTerrainSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
        Err(missing_window())
    }
}

pub mod configure_terrain_brush {
    use super::*;
    use crate::editor::gis3d::modes::view::windows::terrain::config::{missing_window, TerrainBrushSettings, WINDOW_CONTEXT_REQUIRED};
    use semio_framework_value::DslValue;
    use semio_s_artifact_gis_gisterrain_inferences::elevation_edit::metres_to_millimetres;
    use semio_plugin::{ActionArgDef, ArgSchema, FaultCode, FaultOrigin};
    use semio_ui_locale::LocalizedLabel;
    const INVALID: &str = "gis.terrain.brush.settings-invalid";

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
    #[value(rename_all = "camelCase", deny_unknown_fields)]
    #[dsl(keyword = "configure-terrain-brush")]
    pub struct ConfigureTerrainBrush {
        pub radius: u32,
        pub elevation_step_millimetres: u32,
        pub smooth_strength: u32,
    }

    impl ConfigureTerrainBrush {
        pub fn from_action(args: &DslValue) -> Result<Self, Fault> {
            let read = |key: &str| {
                args.get(key).and_then(DslValue::as_f64)
                    .filter(|value| value.fract() == 0.0 && (0.0..=u32::MAX as f64).contains(value))
                    .map(|value| value as u32)
                    .ok_or_else(invalid)
            };
            let elevation_step_millimetres = args.get("elevationStep")
                .and_then(DslValue::as_f64)
                .and_then(metres_to_millimetres)
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(invalid)?;
            let payload = Self { radius: read("radius")?, elevation_step_millimetres, smooth_strength: read("smoothStrength")? };
            payload.settings()?;
            Ok(payload)
        }

        pub fn settings(&self) -> Result<TerrainBrushSettings, Fault> {
            TerrainBrushSettings { radius: self.radius, elevation_step_millimetres: self.elevation_step_millimetres, smooth_strength: self.smooth_strength }
                .validate().map_err(|_| invalid())
        }
    }

    pub fn action_arguments() -> Vec<ActionArgDef> {
        let defaults = TerrainBrushSettings::default();
        let step = f64::from(defaults.elevation_step_millimetres) / 1000.0;
        let maximum_step = f64::from(TerrainBrushSettings::MAX_ELEVATION_STEP_MILLIMETRES) / 1000.0;
        let mut elevation_step = ArgSchema::number(Some(0.001), Some(maximum_step), Some(0.001), false);
        if let ArgSchema::Number { soft_min, soft_max, scale, .. } = &mut elevation_step {
            (*soft_min, *soft_max, *scale) = (Some(0.1), Some(1000.0), Some(semio_framework::manifest::NumberScale::Log));
        }
        vec![
            ActionArgDef::with_schema("radius", LocalizedLabel::native("Radius (samples)", "Radius (Rasterpunkte)"), ArgSchema::number(Some(0.0), Some(32.0), Some(1.0), true)).default_value(&defaults.radius),
            ActionArgDef::with_schema("elevationStep", LocalizedLabel::native("Elevation Step (m)", "Höhenänderung (m)"), elevation_step).default_value(&step),
            ActionArgDef::with_schema("smoothStrength", LocalizedLabel::native("Smoothing (%)", "Glättung (%)"), ArgSchema::number(Some(0.0), Some(100.0), Some(1.0), true)).default_value(&defaults.smooth_strength),
        ]
    }

    pub fn fault_notices() -> [(&'static str, LocalizedLabel); 2] {
        [
            (INVALID, LocalizedLabel::native("Use a whole-number radius and smoothing percent. The elevation step supports millimetre precision.", "Gib Radius und Glättungsstärke als ganze Zahlen ein. Die Höhenänderung ist millimetergenau.")),
            (WINDOW_CONTEXT_REQUIRED, LocalizedLabel::native("Choose the terrain window to configure.", "Wähle das Geländefenster für die Einstellung.")),
        ]
    }

    fn invalid() -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new(INVALID), "Terrain brush settings are outside their ranges.")
    }

    pub fn handle(_payload: &ConfigureTerrainBrush, _doc: &ArtifactView<'_, GisTerrainSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
        Err(missing_window())
    }
}

//#region 🧪️Tests
//#endregion 🧪️Tests
