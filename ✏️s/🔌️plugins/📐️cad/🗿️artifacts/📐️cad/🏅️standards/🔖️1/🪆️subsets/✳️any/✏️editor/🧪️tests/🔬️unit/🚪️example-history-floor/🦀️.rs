//! 🚪️ Laws of the history around an opened example: over a document that holds nobody's work, opening or switching starts a
//! history undo stops at; over one that holds edits, the switch is one undo step that brings them back; an ordinary undo or
//! redo never loads a document. See [`super`].

use super::*;
use semio_plugin::artifact_app_laws::{dispatch_fixture_action, fixture_identity, load_published_documents, settle_framework_reserved_admission, settle_registered_typed_operation};

const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;

fn loads(effects: &[semio_framework::kernel::Effect]) -> bool {
    effects.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::LoadDocument { .. } | semio_framework::kernel::Effect::LoadOperationDocument { .. }))
}

/// 📂️ Opens `example_id` as the shell does and answers the work the document load cost.
async fn open(app: &mut CadFixtureApp, example_id: &str) -> u128 {
    let command = CadCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: example_id.into() });
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), POLICY, &mut fixture_identity(), app.1.cx()).await.expect("open the example");
    let receipt = settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, POLICY, &mut fixture_identity(), app.1.cx()).await.expect("publish the example");
    let before = app.1.cx().original_work_units_spent();
    assert_eq!(load_published_documents(&mut app.0, &receipt.effects, &mut fixture_identity(), app.1.cx()).await.expect("load"), 1, "{example_id} loads once");
    app.1.cx().original_work_units_spent() - before
}

/// ⏪️ One undo or redo: the effects it published and the work it cost.
async fn history(app: &mut CadFixtureApp, verb: &str) -> (Vec<semio_framework::kernel::Effect>, u128) {
    let before = app.1.cx().original_work_units_spent();
    let admitted = dispatch_fixture_action(&mut app.0, verb, None, &meta("local"), &mut fixture_identity(), app.1.cx(), POLICY.close).await.expect("history admission");
    let settled = settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("history commit");
    let receipt = settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, POLICY, &mut fixture_identity(), app.1.cx()).await.expect("history publication");
    let effects = settled.requested_effects.into_iter().chain(receipt.effects).collect();
    (effects, app.1.cx().original_work_units_spent() - before)
}

/// ⚖️ LAW: over a fresh boot and over an untouched example, opening or switching leaves nothing to undo.
#[semio_framework_async_macros::async_test]
async fn an_untouched_document_is_replaced_without_a_way_back() {
    let mut app = new_app().await;
    let house = semio_s_artifact_cad_cad_examples::house::ID;
    for example_id in [house, semio_s_artifact_cad_cad_examples::ID, house] {
        open(&mut app, example_id).await;
        let opened = app.snapshot().expect("snapshot");
        assert!(!loads(&history(&mut app, "undo").await.0), "{example_id}: there is nothing before the opened document");
        assert_eq!(app.snapshot().expect("snapshot"), opened);
    }
    close(&mut app);
}

/// ⚖️ LAW: an edit undoes and redoes without any document load and with a fraction of the work of one; switching away from
/// the edited document keeps it, and one undo brings it back and tells the shell.
#[semio_framework_async_macros::async_test]
async fn a_switch_over_own_edits_is_one_undo_step() {
    let mut app = new_app().await;
    let load_work = open(&mut app, semio_s_artifact_cad_cad_examples::house::ID).await;
    let opened = app.snapshot().expect("snapshot");
    let objects = pane_objects(&app, CadPaneId::Shape).await.len();
    dispatch_original_fixture_command(&mut app.0, &command_from_action("addObject", None), &meta("local"), POLICY, &mut fixture_identity(), app.1.cx()).await.expect("add an object");
    settle(&mut app).await;
    for (verb, count) in [("undo", objects), ("redo", objects + 1)] {
        let (effects, work) = history(&mut app, verb).await;
        assert!(!loads(&effects), "{verb} of an edit loads no document");
        assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), count, "{verb}");
        assert!(work < load_work / 4, "{verb} cost {work} units, loading the document {load_work}");
    }
    open(&mut app, semio_s_artifact_cad_cad_examples::ID).await;
    let (effects, _) = history(&mut app, "undo").await;
    assert!(effects.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::ReplayShellCommand { action_id, .. } if action_id == "shell.documentRestored")), "the shell is told the document came back");
    assert_eq!(load_published_documents(&mut app.0, &effects, &mut fixture_identity(), app.1.cx()).await.expect("restore"), 1);
    assert_eq!(app.snapshot().expect("snapshot"), opened, "the edited document is back");
    assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), objects + 1, "with the edit");
    close(&mut app);
}
