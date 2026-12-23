//! 👯️ Copies one page with its questions behind it.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::commands::selection::next_id;
use crate::editor::forms::support::forms_fault;
use crate::editor::forms::questions::placement::edits;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicate-step")]
pub struct DuplicateStep {
    #[value(default)]
    pub step_id: Option<String>,
}

pub fn handle(payload: &DuplicateStep, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    plan(payload, doc.snapshot, &[])
}

/// 🧭️ The named page, else the selected page.
pub fn plan(payload: &DuplicateStep, snapshot: &FormsSnapshot, selected: &[String]) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let steps = &snapshot.definition.steps;
    let step = payload.step_id.clone().or_else(|| edits::resolve_selection(steps, selected).step).filter(|id| steps.iter().any(|step| step.id == *id)).ok_or_else(|| forms_fault("forms.step.missing"))?;
    Ok(Emit::mutations(edits::duplication(steps, &edits::Selection { step: Some(step), questions: Vec::new() }, &mut next_id)))
}
