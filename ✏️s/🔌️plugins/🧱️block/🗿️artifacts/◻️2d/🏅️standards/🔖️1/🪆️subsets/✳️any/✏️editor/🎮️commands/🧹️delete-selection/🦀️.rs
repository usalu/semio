//! 🧹️ `deleteSelection` command: the selected handles and handle kinds deleted with what references them.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer, Selection};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "deleteSelection")]
pub struct DeleteSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DeleteSelection, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::delete_selection(doc.snapshot, &Selection::of(&payload.ids)), ""))
}
