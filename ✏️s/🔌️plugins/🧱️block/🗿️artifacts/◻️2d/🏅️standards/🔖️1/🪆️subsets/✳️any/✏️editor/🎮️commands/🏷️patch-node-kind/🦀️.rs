//! 🏷️ `patch-node-kind` command: one field of the node kind, its shape or its description.

use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use crate::config::{Block2dConfig, Block2dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchNodeKind")]
pub struct PatchNodeKind {
    pub field: String,
    pub value: String,
}

pub fn handle(payload: &PatchNodeKind, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(crate::edits::answer(crate::edits::patch_node_kind(doc.snapshot, &payload.field, &payload.value), ""))
}
