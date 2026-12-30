//! 🔘️ 🔘️ Forms play app commands command — `patch-question-options`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::editor::forms::support::forms_fault;
use crate::editor::forms::questions::patch_choice;
use crate::editor::forms::questions::visibility::{renamed_option_conditions, ConditionTarget};
use crate::mutations::question_edit_mutations;
use crate::schema::locate_question;
use crate::{forms_steps, op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-question-options")]
pub struct PatchQuestionOptions {
    pub question_ids: Vec<String>,
    pub option_value: String,
    pub field: String,
    pub value_json: String,
}

pub fn handle(payload: &PatchQuestionOptions, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let raw_value = semio_framework_pack_json::parse(&payload.value_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| forms_fault("forms.choice.invalid-json"))?;
    let mut operations = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for id in &payload.question_ids {
        if !seen.insert(id) { continue; }
        let location = locate_question(doc.snapshot, id).ok_or_else(|| forms_fault("forms.choice.missing-question"))?;
        let choices = if matches!(payload.field.as_str(), "rowUp" | "rowDown") { &location.question.rows } else { &location.question.options };
        if !choices.iter().flatten().any(|option| option.value == payload.option_value) { return Err(forms_fault("forms.choice.missing-option")); }
        let next = patch_choice(&location.question, &payload.option_value, &payload.field, &raw_value).map_err(|error| forms_fault(format!("forms.choice.{error}")))?;
        operations.extend(question_edit_mutations(&location.step_id, &location.question, &next));
        if let Some(name) = raw_value.as_str().filter(|name| payload.field == "value" && *name != payload.option_value) {
            operations.extend(dependent_rule_mutations(doc.snapshot, id, &payload.option_value, name));
        }
    }
    if operations.is_empty() {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(operations))
}

/// 🔁️ Rules that compare with a renamed choice follow it inside the same edit.
fn dependent_rule_mutations(snapshot: &FormsSnapshot, question_id: &str, old: &str, new: &str) -> Vec<FormMutation> {
    let steps = forms_steps(snapshot);
    renamed_option_conditions(&steps, question_id, old, new).into_iter().flat_map(|(target, condition)| match target {
        ConditionTarget::Step(id) => vec![FormMutation::ChangeStepCondition(crate::mutations::change_step_condition::mutation::ChangeStepCondition { id: id.into(), new_condition: Some(condition), expected: None })],
        ConditionTarget::Question(id) => locate_question(snapshot, id).map_or_else(Vec::new, |location| {
            let mut next = location.question.clone();
            next.condition = Some(condition);
            question_edit_mutations(&location.step_id, &location.question, &next)
        }),
    }).collect()
}
