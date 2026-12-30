//! 🧩️ `patchAttribute` command: adds, removes, renames or revalues one attribute.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchAttribute")]
pub struct PatchAttribute {
    #[value(default)]
    pub key: String,
    #[value(default)]
    pub field: String,
    #[value(default)]
    pub value: String,
}

pub fn handle(payload: &PatchAttribute, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::patch_attribute(doc.snapshot, &payload.key, &payload.field, &payload.value), ""))
}
