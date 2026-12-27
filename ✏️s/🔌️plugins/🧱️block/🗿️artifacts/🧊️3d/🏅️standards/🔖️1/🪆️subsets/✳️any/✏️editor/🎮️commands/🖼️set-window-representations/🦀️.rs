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
