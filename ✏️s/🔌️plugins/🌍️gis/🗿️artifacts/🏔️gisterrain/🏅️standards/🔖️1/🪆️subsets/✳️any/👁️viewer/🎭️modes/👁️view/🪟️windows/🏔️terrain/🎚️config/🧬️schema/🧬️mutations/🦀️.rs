//! 🧬️ GIS terrain viewer window-config mutations.

use super::{GisTerrainViewerWindowConfig, GisTerrainViewerWindowConfigDiff};
use crate::schema::terrain_descriptor::display::TerrainDisplaySettings;

#[path = "🎥️set-camera/🦀️.rs"]
mod set_camera;
#[path = "🖥️set-terrain-display/🦀️.rs"]
mod set_terrain_display;
pub use set_camera::SetCamera;
pub use set_terrain_display::SetTerrainDisplay;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, dsl::Mutations, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
#[mutations(snapshot = GisTerrainViewerWindowConfig, diff = GisTerrainViewerWindowConfigDiff, schema = "gis.gisterrainviewerwindowcfg", reference = GisTerrainViewerWindowConfig, reference_diff = GisTerrainViewerWindowConfigDiff)]
pub enum GisTerrainViewerWindowConfigMutation {
    #[dsl(key = "set-camera")]
    SetCamera(SetCamera),
    #[dsl(key = "set-terrain-display")]
    SetTerrainDisplay(SetTerrainDisplay),
}

impl store::snapshot_clone_preparation::ConfigApplyMutation<GisTerrainViewerWindowConfig> for GisTerrainViewerWindowConfigMutation {
    fn exchange(self, post: &mut GisTerrainViewerWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetCamera(SetCamera { camera_json }) => Self::SetCamera(SetCamera { camera_json: std::mem::replace(&mut post.camera_json, camera_json) }),
            Self::SetTerrainDisplay(payload) => {
                if let Err(error) = TerrainDisplaySettings::validate(payload.display.clone()) {
                    return Err((error, Self::SetTerrainDisplay(payload)));
                }
                Self::SetTerrainDisplay(SetTerrainDisplay { display: std::mem::replace(&mut post.display, payload.display) })
            }
        })
    }
    fn payload_bytes(&self) -> usize {
        match self {
            Self::SetCamera(SetCamera { camera_json }) => camera_json.len(),
            Self::SetTerrainDisplay(SetTerrainDisplay { display }) => display.mode.len() + display.ramp.len(),
        }
    }
}
