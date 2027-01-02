//! 🧬️ Semantic `Nest3dConfig` mutation vocabulary.

use crate::editor::nest3d::config::{Nest3dConfig, Nest3dConfigDiff};

#[path = "🎥️change-camera/🦀️.rs"]
mod change_camera;
pub use change_camera::ChangeCamera;
#[path = "⚙️change-settings/🦀️.rs"]
mod change_settings;
pub use change_settings::ChangeSettings;
#[path = "🥪️change-view/🦀️.rs"]
mod change_view;
pub use change_view::ChangeView;

/// 🧬️ Every change of `Nest3dConfig`.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = Nest3dConfig, diff = Nest3dConfigDiff, schema = "nest.nest3d.config", reference = Nest3dConfig, reference_diff = Nest3dConfigDiff)]
pub enum Nest3dConfigMutation {
    #[dsl(key = "change-camera")]
    ChangeCamera(ChangeCamera),
    #[dsl(key = "change-settings")]
    ChangeSettings(ChangeSettings),
    #[dsl(key = "change-view")]
    ChangeView(ChangeView),
}

impl store::snapshot_clone_preparation::ConfigApplyMutation<Nest3dConfig> for Nest3dConfigMutation {
    fn exchange(self, post: &mut Nest3dConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::ChangeCamera(ChangeCamera { orbit_target_x, orbit_target_y, orbit_target_z, orbit_yaw, orbit_pitch, orbit_distance }) => Self::ChangeCamera(ChangeCamera {
                orbit_target_x: std::mem::replace(&mut post.orbit_target_x, orbit_target_x),
                orbit_target_y: std::mem::replace(&mut post.orbit_target_y, orbit_target_y),
                orbit_target_z: std::mem::replace(&mut post.orbit_target_z, orbit_target_z),
                orbit_yaw: std::mem::replace(&mut post.orbit_yaw, orbit_yaw),
                orbit_pitch: std::mem::replace(&mut post.orbit_pitch, orbit_pitch),
                orbit_distance: std::mem::replace(&mut post.orbit_distance, orbit_distance),
            }),
            Self::ChangeSettings(ChangeSettings { pin_on_drop, snapping, show_labels, active_tool }) => Self::ChangeSettings(ChangeSettings {
                pin_on_drop: std::mem::replace(&mut post.pin_on_drop, pin_on_drop),
                snapping: std::mem::replace(&mut post.snapping, snapping),
                show_labels: std::mem::replace(&mut post.show_labels, show_labels),
                active_tool: std::mem::replace(&mut post.active_tool, active_tool),
            }),
            Self::ChangeView(ChangeView { section_axis, section_fraction, load_step, target_reveal }) => Self::ChangeView(ChangeView {
                section_axis: std::mem::replace(&mut post.section_axis, section_axis),
                section_fraction: std::mem::replace(&mut post.section_fraction, section_fraction),
                load_step: std::mem::replace(&mut post.load_step, load_step),
                target_reveal: std::mem::replace(&mut post.target_reveal, target_reveal),
            }),
        })
    }

    fn payload_bytes(&self) -> usize {
        match self {
            Self::ChangeSettings(ChangeSettings { active_tool, .. }) => active_tool.len(),
            Self::ChangeView(ChangeView { section_axis, target_reveal, .. }) => section_axis.len().saturating_add(target_reveal.len()),
            Self::ChangeCamera(_) => 0,
        }
    }
}
