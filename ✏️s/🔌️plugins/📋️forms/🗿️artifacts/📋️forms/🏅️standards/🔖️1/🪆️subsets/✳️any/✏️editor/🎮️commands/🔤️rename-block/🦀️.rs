//! 🔤️ Changes the label of one question in place.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::forms::support::forms_fault;
use crate::mutations::question_edit_mutations;
use crate::schema::locate_question;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rename-block")]
pub struct RenameBlock {
    #[value(default)]
    pub step_id: String,
    #[value(default)]
    pub block_id: String,
    #[value(default)]
    pub title: String,
}

pub fn handle(payload: &RenameBlock, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let location = locate_question(doc.snapshot, &payload.block_id).ok_or_else(|| forms_fault("forms.question.missing"))?;
    let mut next = location.question.clone();
    next.label = payload.title.clone();
    Ok(Emit::mutations(question_edit_mutations(&location.step_id, &location.question, &next)))
}
