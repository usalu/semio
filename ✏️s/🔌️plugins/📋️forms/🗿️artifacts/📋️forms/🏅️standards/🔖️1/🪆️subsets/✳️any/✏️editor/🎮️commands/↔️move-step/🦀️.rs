//! 📃️ 📃️ Forms play app commands command — `move-step`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::editor::forms::support::forms_fault;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "move-step")]
pub struct MoveStep {
    pub step_id: String,
    pub index: u64,
}

pub fn handle(payload: &MoveStep, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let steps = &doc.snapshot.definition.steps;
    if !steps.iter().any(|step| step.id == payload.step_id) { return Err(forms_fault("forms.step.missing")); }
    let before_id = steps.iter().filter(|step| step.id != payload.step_id).nth(payload.index as usize).map(|step| step.id.clone());
    Ok(Emit {
        artifact_mutations: vec![FormMutation::ReorderStep(crate::mutations::reorder_step::mutation::ReorderStep { id: payload.step_id.clone(), before_id })],
        ..Default::default()
    })
}
