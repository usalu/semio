//! 🧬️ Semantic `Wfc3dConfig` mutation vocabulary and codecs.

use crate::editor::wfc3d::config::{Wfc3dConfig, Wfc3dConfigDiff};

#[path = "🔄️replace-config/🦀️.rs"]
mod replace_config;
pub use replace_config::ReplaceConfig;
#[path = "🎥️change-camera/🦀️.rs"]
mod change_camera;
pub use change_camera::ChangeCamera;
#[path = "🀄️change-active-tile/🦀️.rs"]
mod change_active_tile;
pub use change_active_tile::ChangeActiveTile;
#[path = "🧭️change-orbit/🦀️.rs"]
mod change_orbit;
pub use change_orbit::ChangeOrbit;
#[path = "👓️change-view/🦀️.rs"]
mod change_view;
pub use change_view::ChangeView;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(tag = "mutation", content = "payload", rename_all = "camelCase")]
#[cfg_attr(test, serde(tag = "mutation", content = "payload", rename_all = "camelCase"))]
#[mutations(snapshot = Wfc3dConfig, diff = Wfc3dConfigDiff, schema = "wfc.wfc3d.config", reference = Wfc3dConfig, reference_diff = Wfc3dConfigDiff)]
pub enum Wfc3dConfigMutation {
    ReplaceConfig(ReplaceConfig),
    ChangeCamera(ChangeCamera),
    ChangeActiveTile(ChangeActiveTile),
    ChangeOrbit(ChangeOrbit),
    ChangeView(ChangeView),
}

impl store::snapshot_clone_preparation::ConfigApplyMutation<Wfc3dConfig> for Wfc3dConfigMutation {
    fn exchange(self, post: &mut Wfc3dConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::ReplaceConfig(ReplaceConfig { config }) => Self::ReplaceConfig(ReplaceConfig { config: std::mem::replace(post, config) }),
            Self::ChangeCamera(ChangeCamera { x, y, zoom }) => Self::ChangeCamera(ChangeCamera {
                x: std::mem::replace(&mut post.camera_x, x),
                y: std::mem::replace(&mut post.camera_y, y),
                zoom: std::mem::replace(&mut post.camera_zoom, zoom),
            }),
            Self::ChangeOrbit(ChangeOrbit { target_x, target_y, target_z, yaw, pitch, distance }) => Self::ChangeOrbit(ChangeOrbit {
                target_x: std::mem::replace(&mut post.orbit_target_x, target_x),
                target_y: std::mem::replace(&mut post.orbit_target_y, target_y),
                target_z: std::mem::replace(&mut post.orbit_target_z, target_z),
                yaw: std::mem::replace(&mut post.orbit_yaw, yaw),
                pitch: std::mem::replace(&mut post.orbit_pitch, pitch),
                distance: std::mem::replace(&mut post.orbit_distance, distance),
            }),
            Self::ChangeActiveTile(ChangeActiveTile { tile_id }) => Self::ChangeActiveTile(ChangeActiveTile { tile_id: std::mem::replace(&mut post.active_tile_id, tile_id) }),
            Self::ChangeView(ChangeView { view_mode, neighbour_depth }) => Self::ChangeView(ChangeView { view_mode: std::mem::replace(&mut post.view_mode, view_mode), neighbour_depth: std::mem::replace(&mut post.neighbour_depth, neighbour_depth) }),
        })
    }

    fn payload_bytes(&self) -> usize {
        match self {
            Self::ReplaceConfig(ReplaceConfig { config }) => config.active_tile_id.len() + config.view_mode.len(),
            Self::ChangeView(ChangeView { view_mode, .. }) => view_mode.len(),
            Self::ChangeActiveTile(ChangeActiveTile { tile_id }) => tile_id.len(),
            Self::ChangeCamera(_) | Self::ChangeOrbit(_) => 0,
        }
    }
}





//#region 🌉️TestBridge

//#endregion 🌉️TestBridge
