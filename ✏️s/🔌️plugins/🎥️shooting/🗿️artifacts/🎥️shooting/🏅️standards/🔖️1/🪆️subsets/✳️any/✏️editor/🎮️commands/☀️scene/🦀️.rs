//! ☀️ Shooting play app commands — scene-lighting setters (sun, ambient, material, shadow). All real,
//! undoable document mutations via `ShootingMutation::PatchScene`.

use crate::editor::shooting::config::{ShootingConfig, ShootingConfigMutation};
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
use crate::ShootingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️SetSunAzimuth
pub mod set_sun_azimuth {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "sun-azimuth")]
    pub struct SetSunAzimuth {
        pub value: f64,
    }

    pub fn handle(payload: &SetSunAzimuth, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneSunAzimuth(crate::mutations::change_scene_sun_azimuth::ChangeSceneSunAzimuth { new_azimuth: payload.value })]))
    }
}
//#endregion 🔖️SetSunAzimuth

//#region 🔖️SetSunElevation
pub mod set_sun_elevation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "sun-elevation")]
    pub struct SetSunElevation {
        pub value: f64,
    }

    pub fn handle(payload: &SetSunElevation, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneSunElevation(crate::mutations::change_scene_sun_elevation::ChangeSceneSunElevation { new_elevation: payload.value })]))
    }
}
//#endregion 🔖️SetSunElevation

//#region 🔖️SetSunIntensity
pub mod set_sun_intensity {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "sun-intensity")]
    pub struct SetSunIntensity {
        pub value: f64,
    }

    pub fn handle(payload: &SetSunIntensity, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneSunIntensity(crate::mutations::change_scene_sun_intensity::ChangeSceneSunIntensity { new_intensity: payload.value })]))
    }
}
//#endregion 🔖️SetSunIntensity

//#region 🔖️SetAmbientIntensity
pub mod set_ambient_intensity {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "ambient-intensity")]
    pub struct SetAmbientIntensity {
        pub value: f64,
    }

    pub fn handle(payload: &SetAmbientIntensity, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneAmbientIntensity(crate::mutations::change_scene_ambient_intensity::ChangeSceneAmbientIntensity { new_intensity: payload.value })]))
    }
}
//#endregion 🔖️SetAmbientIntensity

//#region 🔖️SetMaterialRoughness
pub mod set_material_roughness {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "material-roughness")]
    pub struct SetMaterialRoughness {
        pub value: f64,
    }

    pub fn handle(payload: &SetMaterialRoughness, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneMaterialRoughness(crate::mutations::change_scene_material_roughness::ChangeSceneMaterialRoughness { new_roughness: payload.value })]))
    }
}
//#endregion 🔖️SetMaterialRoughness

//#region 🔖️SetShadowEnabled
pub mod set_shadow_enabled {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "shadow-enabled")]
    pub struct SetShadowEnabled {
        pub value: bool,
    }

    pub fn handle(payload: &SetShadowEnabled, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneShadowEnabled(crate::mutations::change_scene_shadow_enabled::ChangeSceneShadowEnabled { new_enabled: payload.value })]))
    }
}
//#endregion 🔖️SetShadowEnabled

//#region 🔖️SetShadowOpacity
pub mod set_shadow_opacity {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "shadow-opacity")]
    pub struct SetShadowOpacity {
        pub value: f64,
    }

    pub fn handle(payload: &SetShadowOpacity, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if !payload.value.is_finite() || !(0.0..=1.0).contains(&payload.value) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("shooting.shadow.value-invalid"), "Shadow opacity must be between 0 and 1."));
        }
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneShadowOpacity(crate::mutations::change_scene_shadow_opacity::ChangeSceneShadowOpacity { new_opacity: payload.value })]))
    }
}
//#endregion 🔖️SetShadowOpacity

//#region 🔖️SetShadowSoftness
pub mod set_shadow_softness {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "shadow-softness")]
    pub struct SetShadowSoftness {
        pub value: f64,
    }

    pub fn handle(payload: &SetShadowSoftness, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if !payload.value.is_finite() || !(0.0..=1.0).contains(&payload.value) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("shooting.shadow.value-invalid"), "Shadow softness must be between 0 and 1."));
        }
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneShadowSoftness(crate::mutations::change_scene_shadow_softness::ChangeSceneShadowSoftness { new_softness: payload.value })]))
    }
}
//#endregion 🔖️SetShadowSoftness

//#region 🔖️ToggleSun
pub mod toggle_sun {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "toggle-sun")]
    pub struct ToggleSun {
        pub value: bool,
    }

    pub fn handle(payload: &ToggleSun, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::mutations(vec![ShootingMutation::ChangeSceneSunEnabled(crate::mutations::change_scene_sun_enabled::ChangeSceneSunEnabled { new_enabled: payload.value })]))
    }
}
//#endregion 🔖️ToggleSun

//#region 🧪️Tests

//#endregion 🧪️Tests
