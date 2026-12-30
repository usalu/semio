//! 🏷️ `patch-metadata` command: one tag, author, attribute, compatibility rule or the meta description added, replaced or removed.

use crate::metadata::metadata_mutations;
use crate::refusal::{refusal, METADATA_INVALID};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchMetadata")]
pub struct PatchMetadata {
    pub field: String,
    #[value(default)]
    pub id: String,
    #[value(default)]
    pub key: String,
    #[value(default)]
    pub value: String,
}

pub fn handle(payload: &PatchMetadata, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let mutations = metadata_mutations(doc.snapshot, &payload.field, &payload.id, &payload.key, &payload.value).ok_or_else(|| refusal(METADATA_INVALID))?;
    Ok(Emit::mutations(mutations))
}
