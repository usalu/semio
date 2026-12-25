//! ❓️ ❓️ Forms play app commands command — `add-question`.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::schema::create_form_id;
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

use crate::editor::forms::questions::default_question_for_kind;
use crate::editor::forms::support::forms_fault;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-question")]
pub struct AddQuestion {
    pub kind: String,
    pub step_id: Option<String>,
    #[value(default)]
    pub index: Option<u64>,
}

// 🕹️ Selection stays framework-owned: the command reads it to place the question and never writes it.
pub fn handle(payload: &AddQuestion, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    plan(payload, doc.snapshot, &[])
}

/// 📍️ The new question lands at the named index, else behind the selection, else at the end of the page.
pub fn plan(payload: &AddQuestion, spec: &FormsSnapshot, selected: &[String]) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    use crate::editor::forms::questions::placement::{create_question_event, edits};
    let steps = &spec.definition.steps;
    let selection = edits::resolve_selection(steps, selected);
    let (step_id, index) = if selection.is_empty() { (payload.step_id.clone(), None) } else { edits::insertion_point(steps, &selection, payload.step_id.as_deref()) };
    let question = default_question_for_kind(&payload.kind, create_form_id("q"));
    let mut mutation = create_question_event(&spec.definition, question, step_id.as_deref(), &create_form_id("step")).map_err(|error| forms_fault(format!("forms.question.{error}")))?;
    if let FormMutation::CreateBlock(create) = &mut mutation {
        create.index = payload.index.map(|index| index as usize).or(index);
    }
    Ok(Emit { artifact_mutations: vec![mutation], ..Default::default() })
}

/// 🌍️ Puts what `addStep`, `addBlock` and `dropQuestionKind` seeded into the author's language before it is stored.
pub fn localize_seeds(mutations: &mut [FormMutation], german: bool) {
    use crate::editor::forms::questions::{localize_seed_question, localized_seed};
    for mutation in mutations {
        match mutation {
            FormMutation::CreateBlock(create) => localize_seed_question(&mut create.block, german),
            FormMutation::CreateStep(create) => {
                create.step.title = match create.step.title.strip_prefix("Step ") {
                    Some(number) if german => format!("Schritt {number}"),
                    _ => localized_seed(&create.step.title, german),
                };
                for block in &mut create.step.blocks { localize_seed_question(block, german); }
            }
            _ => {}
        }
    }
}
