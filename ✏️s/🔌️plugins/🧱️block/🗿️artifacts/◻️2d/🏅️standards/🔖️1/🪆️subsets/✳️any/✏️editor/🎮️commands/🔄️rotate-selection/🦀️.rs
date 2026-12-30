//! 🔄️ `rotateSelection` command: the turned handles rotated around the centre, as one edit.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rotateSelection")]
pub struct RotateSelection {
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub angle: f64,
}

pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::rotate(doc.snapshot, &payload.ids, payload.angle), ""))
}
