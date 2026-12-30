//! 🚚️ `translateSelection` command: the dragged handles moved by a canvas offset, as one edit.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "translateSelection")]
pub struct TranslateSelection {
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub dx: f64,
    #[value(default)]
    pub dy: f64,
    #[value(default)]
    pub free: bool,
}

pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::translate(doc.snapshot, &payload.ids, payload.dx, payload.dy, payload.free), ""))
}
