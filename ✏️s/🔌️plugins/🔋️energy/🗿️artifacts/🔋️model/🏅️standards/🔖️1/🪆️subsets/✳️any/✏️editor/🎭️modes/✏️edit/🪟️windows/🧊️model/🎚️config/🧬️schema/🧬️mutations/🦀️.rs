//! 🧬️ Energy model 3d window-config mutations — `set-camera`, `set-hidden-zones`, `show-view` and `restore-view`.

use super::{EnergyModelCameraPose, EnergyModelWindowConfig, EnergyModelWindowConfigDiff};
#[path = "🎥️set-camera/🦀️.rs"]
mod set_camera;
pub use set_camera::SetCamera;
#[path = "👁️set-hidden-zones/🦀️.rs"]
mod set_hidden_zones;
pub use set_hidden_zones::SetHiddenZones;
#[path = "🧭️restore-view/🦀️.rs"]
mod restore_view;
#[path = "🧭️show-view/🦀️.rs"]
mod show_view;
pub use restore_view::{EnergyModelViewState, RestoreView};
pub use show_view::ShowView;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(tag = "kind", rename_all = "kebab-case")]
#[mutations(snapshot = EnergyModelWindowConfig, diff = EnergyModelWindowConfigDiff, schema = "energy.model3dwindowconfig", reference = EnergyModelWindowConfig, reference_diff = EnergyModelWindowConfigDiff)]
pub enum EnergyModelWindowConfigMutation {
    #[dsl(key = "set-camera")]
    SetCamera(SetCamera),
    #[dsl(key = "set-hidden-zones")]
    SetHiddenZones(SetHiddenZones),
    #[dsl(key = "show-view")]
    ShowView(ShowView),
    #[dsl(key = "restore-view")]
    RestoreView(RestoreView),
}





//#region 🌉️TestBridge

//#endregion 🌉️TestBridge
