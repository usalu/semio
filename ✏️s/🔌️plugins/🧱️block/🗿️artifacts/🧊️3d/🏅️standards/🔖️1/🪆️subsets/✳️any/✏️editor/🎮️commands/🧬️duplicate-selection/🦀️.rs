//! 🧬️ `duplicate-selection` command: copies of the selected rows, selected in their place.

use crate::selection::{duplicate, select};
use crate::refusal::{refusal, SELECTION_EMPTY};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicateSelection")]
pub struct DuplicateSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DuplicateSelection, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    let (mutations, targets) = duplicate(doc.snapshot, &payload.ids);
    let interaction_writes = select(targets);
    Ok(Emit { artifact_mutations: mutations, interaction_writes, ..Default::default() })
}
