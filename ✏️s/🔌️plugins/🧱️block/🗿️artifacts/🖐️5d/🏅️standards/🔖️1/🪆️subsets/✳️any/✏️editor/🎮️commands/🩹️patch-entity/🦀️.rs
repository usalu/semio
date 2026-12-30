//! 🩹️ Block 5D play app command — `patch-entity`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchEntity")]
pub struct PatchEntity {
    pub entity: String,
    pub id: String,
    #[value(default)]
    pub ids: Vec<String>,
    pub field: String,
    pub value: String,
}

pub fn handle(payload: &PatchEntity, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(crate::entities::patch_targets(doc.snapshot, &payload.entity, &payload.id, &payload.ids, &payload.field, &payload.value).map_or_else(|_| Emit::default(), Emit::mutations))
}
