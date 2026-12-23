//! ❓️ ❓️ Forms play app commands command — `remove-question`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::editor::forms::support::forms_fault;
use crate::schema::locate_question;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "remove-question")]
pub struct RemoveQuestion {
    pub question_id: String,
}

// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: no longer prunes the deleted question
// out of a config-owned selection list here — the framework's own `revalidate_interaction_state_after_
// document_change` prunes the "fields" domain's selection against `interaction_topology` after every
// document dispatch, so a deleted question's id is pruned automatically.
pub fn handle(payload: &RemoveQuestion, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let spec = doc.snapshot;
    let location = locate_question(spec, &payload.question_id).ok_or_else(|| forms_fault("forms.question.missing"))?;
    Ok(Emit {
        artifact_mutations: vec![FormMutation::DeleteBlock(crate::mutations::delete_block::mutation::DeleteBlock { step_id: location.step_id, id: payload.question_id.clone() })],
        ..Default::default()
    })
}
