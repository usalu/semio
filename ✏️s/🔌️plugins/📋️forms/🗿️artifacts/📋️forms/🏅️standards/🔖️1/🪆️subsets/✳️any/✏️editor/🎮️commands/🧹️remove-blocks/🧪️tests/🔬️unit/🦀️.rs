//! ⚖️ Every selection gesture is one undo step, also when it removes a page with its questions.

use crate::editor::forms::commands::add_question::AddQuestion;
use crate::editor::forms::commands::clipboard;
use crate::editor::forms::commands::duplicate_blocks::DuplicateBlocks;
use crate::editor::forms::commands::remove_blocks::RemoveBlocks;
use crate::editor::forms::commands::remove_step::RemoveStep;
use crate::editor::forms::unit_tests::context::{dispatch, forms_app, OwnedFormsApp};
use crate::editor::forms::FormsCommand;

fn shape(snapshot: &crate::FormsSnapshot) -> (usize, usize) {
    (snapshot.definition.steps.len(), snapshot.definition.steps.iter().map(|step| step.blocks.len()).sum())
}

async fn two_questions() -> (OwnedFormsApp, Vec<String>) {
    let mut app = forms_app().await;
    for _ in 0..2 { dispatch(&mut app, FormsCommand::AddQuestion(AddQuestion { kind: "text".into(), step_id: None, index: None })).await; }
    let ids = app.snapshot().expect("projection").definition.steps.iter().flat_map(|step| &step.blocks).map(|question| question.id.clone()).collect();
    (app, ids)
}

async fn one_undo_step(app: &mut OwnedFormsApp, command: FormsCommand, before: (usize, usize), after: (usize, usize)) {
    semio_plugin::artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, command, |app| shape(&app.snapshot().expect("projection")), before, after, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

#[semio_framework_async_macros::async_test]
async fn removing_several_questions_is_one_undo_step() {
    let (mut app, ids) = two_questions().await;
    let before = shape(&app.snapshot().expect("projection"));
    one_undo_step(&mut app, FormsCommand::RemoveBlocks(RemoveBlocks { block_ids: ids.clone(), selection: None }), before, (before.0, before.1 - ids.len())).await;
}

#[semio_framework_async_macros::async_test]
async fn removing_a_page_with_its_questions_is_one_undo_step() {
    let (mut app, _) = two_questions().await;
    let snapshot = app.snapshot().expect("projection");
    let before = shape(&snapshot);
    let step = snapshot.definition.steps.iter().find(|step| !step.blocks.is_empty()).expect("page");
    let after = (before.0 - 1, before.1 - step.blocks.len());
    one_undo_step(&mut app, FormsCommand::RemoveStep(RemoveStep { step_id: step.id.clone() }), before, after).await;
}

#[semio_framework_async_macros::async_test]
async fn duplicating_several_questions_is_one_undo_step() {
    let (mut app, ids) = two_questions().await;
    let before = shape(&app.snapshot().expect("projection"));
    one_undo_step(&mut app, FormsCommand::DuplicateBlocks(DuplicateBlocks { block_ids: ids.clone(), selection: None }), before, (before.0, before.1 + ids.len())).await;
}

#[semio_framework_async_macros::async_test]
async fn a_copied_selection_pastes_behind_itself_under_new_identities() {
    let (app, ids) = two_questions().await;
    let steps = app.snapshot().expect("projection").definition.steps.clone();
    let text = clipboard::fragment_text(&steps, &ids).expect("fragment");
    let events = clipboard::paste_events(&steps, clipboard::anchor(&steps, &ids), &text).expect("paste");
    assert_eq!(events.len(), ids.len());
    assert_eq!(clipboard::paste_events(&steps, None, "not a fragment").is_err(), true);
}

#[test]
fn refused_input_has_an_english_and_german_notice() {
    use crate::editor::forms::support::{fault_notices, forms_fault};
    let notices = fault_notices();
    for code in ["forms.selection.empty", "forms.options.too-many", "forms.patch.invalid-rules", "forms.form.invalid-value"] {
        assert!(notices.iter().any(|(known, _)| *known == forms_fault(code).code.0.as_str()), "{code}");
    }
    let definitions = semio_framework::fault_notice_definitions(notices);
    assert!(semio_framework::validate_fault_notices(&definitions).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn an_empty_selection_is_refused_instead_of_ignored() {
    let (app, _) = two_questions().await;
    let snapshot = app.snapshot().expect("projection");
    let refused = crate::editor::forms::commands::remove_blocks::plan(&RemoveBlocks { block_ids: Vec::new(), selection: Some(true) }, &snapshot, &[]).err().expect("refusal");
    assert_eq!(refused.message, "forms.selection.empty");
}
