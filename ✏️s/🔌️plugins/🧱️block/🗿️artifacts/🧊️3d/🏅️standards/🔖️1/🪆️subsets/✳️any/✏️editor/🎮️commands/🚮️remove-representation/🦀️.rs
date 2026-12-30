//! 🚮️ Block 3D play app command — `remove-representation`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeRepresentation")]
pub struct RemoveRepresentation {
    pub id: String,
}

pub fn handle(payload: &RemoveRepresentation, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if !doc.snapshot.representations.iter().any(|representation| representation.id == payload.id) {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_representations::delete_representation::delete_representation(payload.id.clone())]))
}
