//! 📃️ 📃️ Forms play app commands command — `add-step`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::schema::create_form_id;
use crate::{forms_steps, op::FormMutation, FormStep, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-step")]
pub struct AddStep {}

pub fn handle(payload: &AddStep, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    plan(payload, doc.snapshot, &[])
}

/// 📍️ The new page lands behind the selected page or selection, else at the end.
pub fn plan(_payload: &AddStep, spec: &FormsSnapshot, selected: &[String]) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    use crate::editor::forms::questions::placement::edits;
    let index = edits::step_insert_index(&spec.definition.steps, &edits::resolve_selection(&spec.definition.steps, selected));
    let step = FormStep { id: create_form_id("step"), title: format!("Step {}", forms_steps(spec).len() + 1), description: None, blocks: Vec::new(), condition: None };
    Ok(Emit { artifact_mutations: vec![FormMutation::CreateStep(crate::mutations::create_step::mutation::CreateStep { step, index })], ..Default::default() })
}

//#region 🧪️Tests

//#endregion 🧪️Tests
