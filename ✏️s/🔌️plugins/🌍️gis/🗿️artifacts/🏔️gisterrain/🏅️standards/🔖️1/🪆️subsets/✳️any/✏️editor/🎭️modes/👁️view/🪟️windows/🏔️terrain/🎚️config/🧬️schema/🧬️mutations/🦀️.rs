//! 🧬️ Transparent GIS 3D configuration mutation roster.
use super::{GisTerrainWindowConfig, GisTerrainWindowConfigDiff, TerrainBrushSettings, TerrainDisplaySettings};
use semio_framework_value_derive::{FromValue, ToValue};
//#region 🧬️Leaves
#[path = "🎥️camera/🦀️.rs"]
mod set_camera;
pub use set_camera::SetCamera;
#[path = "🖌️brush/🦀️.rs"]
mod set_terrain_brush;
pub use set_terrain_brush::SetTerrainBrush;
#[path = "🖥️display/🦀️.rs"]
mod set_terrain_display;
pub use set_terrain_display::SetTerrainDisplay;
//#endregion 🧬️Leaves
//#region 🧬️Aggregate
#[derive(Clone, Debug, PartialEq, dsl::Mutations, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "operation", rename_all = "camelCase", deny_unknown_fields)]
#[mutations(snapshot = GisTerrainWindowConfig, diff = GisTerrainWindowConfigDiff, schema = "gis.gisterrainwindowcfg", reference = GisTerrainWindowConfig, reference_diff = GisTerrainWindowConfigDiff)]
pub enum GisTerrainWindowConfigMutation {
    SetCamera(SetCamera),
    SetTerrainBrush(SetTerrainBrush),
    SetTerrainDisplay(SetTerrainDisplay),
}
impl store::snapshot_clone_preparation::ConfigApplyMutation<GisTerrainWindowConfig> for GisTerrainWindowConfigMutation {
    fn exchange(self, post: &mut GisTerrainWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetCamera(SetCamera { camera_json }) => Self::SetCamera(SetCamera { camera_json: std::mem::replace(&mut post.camera_json, camera_json) }),
            Self::SetTerrainBrush(payload) => {
                if let Err(error) = payload.brush.map(TerrainBrushSettings::validate).transpose() {
                    return Err((error, Self::SetTerrainBrush(payload)));
                }
                Self::SetTerrainBrush(SetTerrainBrush { brush: std::mem::replace(&mut post.brush, payload.brush) })
            }
            Self::SetTerrainDisplay(payload) => {
                if let Err(error) = payload.display.clone().map(TerrainDisplaySettings::validate).transpose() {
                    return Err((error, Self::SetTerrainDisplay(payload)));
                }
                Self::SetTerrainDisplay(SetTerrainDisplay { display: std::mem::replace(&mut post.display, payload.display) })
            }
        })
    }
    fn payload_bytes(&self) -> usize {
        match self {
            Self::SetCamera(SetCamera { camera_json }) => camera_json.len(),
            Self::SetTerrainBrush(payload) => payload.brush.map_or(0, |_| std::mem::size_of::<TerrainBrushSettings>()),
            Self::SetTerrainDisplay(payload) => payload.display.as_ref().map_or(0, |display| display.mode.len() + display.ramp.len() + 2 * std::mem::size_of::<u32>()),
        }
    }
}

//#endregion 🧬️Aggregate
