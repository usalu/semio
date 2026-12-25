//! 🧬️ Semantic `Nest2dConfig` mutation vocabulary.

use crate::editor::nest2d::config::{Nest2dConfig, Nest2dConfigDiff};

#[path = "🎥️change-camera/🦀️.rs"]
mod change_camera;
pub use change_camera::ChangeCamera;
#[path = "⚙️change-settings/🦀️.rs"]
mod change_settings;
pub use change_settings::ChangeSettings;

/// 🧬️ Every change of `Nest2dConfig`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = Nest2dConfig, diff = Nest2dConfigDiff, schema = "nest.nest2d.config", reference = Nest2dConfig, reference_diff = Nest2dConfigDiff)]
pub enum Nest2dConfigMutation {
    #[dsl(key = "change-camera")]
    ChangeCamera(ChangeCamera),
    #[dsl(key = "change-settings")]
    ChangeSettings(ChangeSettings),
}

impl store::snapshot_clone_preparation::ConfigApplyMutation<Nest2dConfig> for Nest2dConfigMutation {
    fn exchange(self, post: &mut Nest2dConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::ChangeCamera(ChangeCamera { camera_x, camera_y, camera_zoom }) => Self::ChangeCamera(ChangeCamera {
                camera_x: std::mem::replace(&mut post.camera_x, camera_x),
                camera_y: std::mem::replace(&mut post.camera_y, camera_y),
                camera_zoom: std::mem::replace(&mut post.camera_zoom, camera_zoom),
            }),
            Self::ChangeSettings(ChangeSettings { pin_on_drop, snapping, show_labels, active_tool }) => Self::ChangeSettings(ChangeSettings {
                pin_on_drop: std::mem::replace(&mut post.pin_on_drop, pin_on_drop),
                snapping: std::mem::replace(&mut post.snapping, snapping),
                show_labels: std::mem::replace(&mut post.show_labels, show_labels),
                active_tool: std::mem::replace(&mut post.active_tool, active_tool),
            }),
        })
    }

    fn payload_bytes(&self) -> usize {
        match self {
            Self::ChangeSettings(ChangeSettings { active_tool, .. }) => active_tool.len(),
            Self::ChangeCamera(_) => 0,
        }
    }
}
