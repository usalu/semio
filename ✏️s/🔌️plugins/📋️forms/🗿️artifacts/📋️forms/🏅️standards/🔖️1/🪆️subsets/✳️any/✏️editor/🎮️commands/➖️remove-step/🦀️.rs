//! 📃️ 📃️ Forms play app commands command — `remove-step`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::editor::forms::support::forms_fault;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "remove-step")]
pub struct RemoveStep {
    pub step_id: String,
}

// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: no longer prunes the removed step's
// questions out of a config-owned selection list here — the framework's own
// `revalidate_interaction_on_document_change` prunes the "fields" domain's selection against
// `interaction_topology` after every document dispatch, so deleted ids are pruned automatically.
pub fn handle(payload: &RemoveStep, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    if !doc.snapshot.definition.steps.iter().any(|step| step.id == payload.step_id) {
        return Err(forms_fault("forms.step.missing"));
    }
    Ok(Emit { artifact_mutations: vec![FormMutation::DeleteStep(crate::mutations::delete_step::mutation::DeleteStep { id: payload.step_id.clone() })], ..Default::default() })
}
