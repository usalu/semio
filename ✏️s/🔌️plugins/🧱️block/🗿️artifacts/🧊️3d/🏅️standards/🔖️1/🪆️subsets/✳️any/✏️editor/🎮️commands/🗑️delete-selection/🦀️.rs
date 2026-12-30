//! 🗑️ `delete-selection` command: every selected connection point and representation, as one edit.

use crate::selection::delete_mutations;
use crate::refusal::{refusal, SELECTION_EMPTY};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "deleteSelection")]
pub struct DeleteSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DeleteSelection, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    Ok(Emit::mutations(delete_mutations(doc.snapshot, &payload.ids)))
}
