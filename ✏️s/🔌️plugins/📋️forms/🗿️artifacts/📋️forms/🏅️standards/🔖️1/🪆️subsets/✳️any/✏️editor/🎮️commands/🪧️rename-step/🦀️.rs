//! 🪧️ Changes the title of one page in place.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::support::forms_fault;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rename-step")]
pub struct RenameStepTitle {
    #[value(default)]
    pub step_id: String,
    #[value(default)]
    pub title: String,
}

pub fn handle(payload: &RenameStepTitle, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    if !doc.snapshot.definition.steps.iter().any(|step| step.id == payload.step_id) { return Err(forms_fault("forms.step.missing")); }
    Ok(Emit::mutations(vec![FormMutation::RenameStep(crate::mutations::rename_step::mutation::RenameStep { id: payload.step_id.clone(), new_title: payload.title.clone(), expected: None })]))
}
