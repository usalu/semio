//! 📃️ 📃️ Forms play app commands command — `patch-step`.

use crate::editor::forms::questions::visibility::{patch_condition, ConditionTarget};
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::editor::forms::support::forms_fault;
use semio_framework_pack_json::Value;
use crate::{forms_steps, op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-step")]
pub struct PatchStep {
    pub step_id: String,
    pub field: String,
    pub value: String,
}

/// ✏️ Ticket 26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM: `FormMutation` has no whole-step-replace
/// variant (the old `UpdateStep{step}` is banned whole-snapshot-shaped vocabulary at the
/// per-collection scale) — emits the granular `RenameStep`/`ChangeStepDescription` verb the field
/// actually maps onto instead of building a whole replacement `FormStep`.
pub fn handle(payload: &PatchStep, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let spec = doc.snapshot;
    if !forms_steps(spec).iter().any(|step| step.id == payload.step_id) {
        return Err(forms_fault("forms.step.missing"));
    }
    if let Some(edit) = payload.field.strip_prefix("condition.") {
        let (action, path) = edit.split_once(':').unwrap_or((edit, ""));
        let condition = patch_condition(&forms_steps(spec), ConditionTarget::Step(&payload.step_id), path, action, &Value::from(payload.value.as_str())).map_err(|error| forms_fault(format!("forms.patch.{error}")))?;
        return Ok(Emit::mutations(vec![FormMutation::ChangeStepCondition(crate::mutations::change_step_condition::mutation::ChangeStepCondition { id: payload.step_id.clone(), new_condition: condition, expected: None })]));
    }
    let mutation = match payload.field.as_str() {
        "title" => FormMutation::RenameStep(crate::mutations::rename_step::mutation::RenameStep { id: payload.step_id.clone(), new_title: payload.value.clone(), expected: None }),
        "description" => {
            FormMutation::ChangeStepDescription(crate::mutations::change_step_description::mutation::ChangeStepDescription { id: payload.step_id.clone(), new_description: Some(payload.value.clone()).filter(|description| !description.is_empty()), expected: None })
        }
        _ => return Err(forms_fault("forms.step.unknown-field")),
    };
    Ok(Emit::mutations(vec![mutation]))
}

/// 🔤️ A number or toggle control sends its own type; this payload carries text.
pub fn text_value(args: semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    use semio_framework_value::DslValue;
    let DslValue::Object(entries) = args else { return args; };
    DslValue::Object(entries.into_iter().map(|(key, value)| {
        let value = match value {
            DslValue::Number(_) if key == "value" => DslValue::String(value.as_f64().map(|number| number.to_string()).unwrap_or_default()),
            DslValue::Bool(flag) if key == "value" => DslValue::String(flag.to_string()),
            other => other,
        };
        (key, value)
    }).collect())
}
