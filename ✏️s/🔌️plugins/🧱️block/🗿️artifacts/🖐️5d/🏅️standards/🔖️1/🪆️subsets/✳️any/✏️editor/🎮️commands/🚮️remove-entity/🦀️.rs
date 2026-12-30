//! 🚮️ Block 5D play app command — `remove-entity`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeEntity")]
pub struct RemoveEntity {
    pub entity: String,
    pub id: String,
}

pub fn handle(payload: &RemoveEntity, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(crate::entities::remove(doc.snapshot, &payload.entity, &payload.id).map_or_else(|_| Emit::default(), Emit::mutations))
}
