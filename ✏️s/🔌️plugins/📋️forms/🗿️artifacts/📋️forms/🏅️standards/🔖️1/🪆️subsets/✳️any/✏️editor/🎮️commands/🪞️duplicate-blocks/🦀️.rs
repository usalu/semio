//! 🪞️ Copies the named or selected questions, or the selected page, behind the originals.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::commands::selection::{next_id, targets};
use crate::editor::forms::questions::placement::edits;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicate-blocks")]
pub struct DuplicateBlocks {
    #[value(default)]
    pub block_ids: Vec<String>,
    #[value(default)]
    pub selection: Option<bool>,
}

pub fn handle(payload: &DuplicateBlocks, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    plan(payload, doc.snapshot, &[])
}

/// 🧭️ One batch of create events, so one undo step.
pub fn plan(payload: &DuplicateBlocks, snapshot: &FormsSnapshot, selected: &[String]) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let steps = &snapshot.definition.steps;
    Ok(Emit::mutations(edits::duplication(steps, &targets(steps, &payload.block_ids, selected)?, &mut next_id)))
}
