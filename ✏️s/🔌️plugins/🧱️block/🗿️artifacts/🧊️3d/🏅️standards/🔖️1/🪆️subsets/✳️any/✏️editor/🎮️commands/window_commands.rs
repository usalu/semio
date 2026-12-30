//! 🎮️ Related Block3D commands.

pub mod set_active_representation {
//! 🪟️ 🪟️ Block 3D play app commands command — `set-active-representation`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setActiveRepresentation")]
pub struct SetActiveRepresentation {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub representation_id: Option<String>,
}

pub fn handle(payload: &SetActiveRepresentation, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::SetActiveRepresentation { representation_id: payload.representation_id.clone() }]))
}

}

pub mod set_window_representations {
//! 🖼️ Block 3D play app command — `set-window-representations`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setWindowRepresentations")]
pub struct SetWindowRepresentations {
    pub window_id: String,
    pub representation_ids: Option<Vec<String>>,
}

pub fn handle(payload: &SetWindowRepresentations, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let Some(representation_ids) = &payload.representation_ids else { return Ok(Emit::default()); };
    let hidden_representation_ids = if representation_ids.is_empty() { Vec::new() } else { doc.snapshot.representations.iter().filter(|representation| !representation_ids.contains(&representation.id)).map(|representation| representation.id.clone()).collect() };
    Ok(Emit::config(vec![Block3dConfigMutation::SetWindowHiddenRepresentations { window_id: payload.window_id.clone(), hidden_representation_ids }]))
}

}

pub mod set_window_arrangement {
//! ↔️ Block 3D play app command — `set-window-arrangement`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setWindowArrangement")]
pub struct SetWindowArrangement {
    pub window_id: String,
    pub arrangement: String,
}

pub fn handle(payload: &SetWindowArrangement, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::SetWindowArrangement { window_id: payload.window_id.clone(), arrangement: payload.arrangement.clone() }]))
}

}

pub mod set_window_spacing {
//! 📐️ Block 3D play app command — `set-window-spacing`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setWindowSpacing")]
pub struct SetWindowSpacing {
    pub window_id: String,
    pub spacing: f64,
}

pub fn handle(payload: &SetWindowSpacing, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::SetWindowSpacing { window_id: payload.window_id.clone(), spacing: payload.spacing }]))
}

}

pub mod toggle_window_representation {
//! 🔀️ Block 3D play app command — `toggle-window-representation`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "toggleWindowRepresentation")]
pub struct ToggleWindowRepresentation {
    pub window_id: String,
    pub representation_id: String,
    pub visible: bool,
}

pub fn handle(payload: &ToggleWindowRepresentation, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::ToggleWindowRepresentation { window_id: payload.window_id.clone(), representation_id: payload.representation_id.clone(), visible: payload.visible }]))
}

}

pub mod set_camera {
//! 🎥️ 🎥️ Block 3D play app command command — `set-camera`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_plugin_block::BlockCamera3d;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setCamera")]
pub struct SetCamera {
    pub camera: BlockCamera3d,
}

pub fn handle(payload: &SetCamera, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::SetCamera { camera: payload.camera.clone() }]))
}

}

pub mod standard_view {
//! 🧭️ `standard-view` command: the camera looks at its target from a fixed direction, keeping its distance.

use crate::refusal::{refusal, VALUE_INVALID};
use crate::selection::{standard_camera, viewing_camera};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "standardView")]
pub struct StandardView {
    pub view: String,
}

pub fn handle(payload: &StandardView, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let current = viewing_camera(doc.snapshot, cfg.snapshot.camera.as_ref());
    let camera = standard_camera(&current, &payload.view).ok_or_else(|| refusal(VALUE_INVALID))?;
    Ok(Emit::config(vec![Block3dConfigMutation::SetCamera { camera }]))
}

}
