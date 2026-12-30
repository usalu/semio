//! 🩺️ `patch-vortex` command: one field of every selected connection point.

use crate::refusal::{refusal, SELECTION_EMPTY, VALUE_INVALID};
use crate::selection::{patch_mutations, patch_value_is_readable};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchVortex")]
pub struct PatchVortex {
    #[value(default)]
    pub ids: Vec<String>,
    pub field: String,
    #[value(default)]
    pub value: String,
}

pub fn handle(payload: &PatchVortex, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    if !patch_value_is_readable(&payload.field, &payload.value) {
        return Err(refusal(VALUE_INVALID));
    }
    Ok(Emit::mutations(patch_mutations(doc.snapshot, &payload.ids, &payload.field, &payload.value)))
}
