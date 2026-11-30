//! 🕰️ Process3d history archive door: a document carrying commits, checkpoints and alternatives restores through the viewer role switch and the Import Document door with its history intact.

extern crate semio_os_kernel as protocol;

use semio_s_artifact_process_process3d_harness as context;

use context::{action, dispatch};
use semio_framework::DslValue;
use semio_plugin::artifact_app_laws::{admit_document_archive_load, fixture_renew_turn, meta, new_app_with_registry_and_members, OriginalFixtureCaller, OriginalFixtureScope};
use semio_plugin::{PluginApp, VcsArtifactApp, ViewerApp};
use semio_s_artifact_process_process3d_commands::step::add_step;
use semio_s_artifact_process_process3d_editor::Process3dCommand;
use semio_s_artifact_process_process3d_viewer::{create_process3d_viewer, Process3dViewer};

type ViewerRaw = VcsArtifactApp<ViewerApp<Process3dViewer>, semio_s_artifact_stdio_semio::SemioMembers>;

struct ViewerFixture(ViewerRaw, OriginalFixtureScope);

impl Drop for ViewerFixture {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid viewer close");
        }
    }
}

fn viewer_manifest() -> semio_plugin::App {
    semio_plugin::App { definition: create_process3d_viewer(), examples: Vec::new() }
}

fn fresh_viewer() -> ViewerFixture {
    let scope = OriginalFixtureScope::admit();
    let mut app = ::semio_framework_async::poll::resolve_ready(new_app_with_registry_and_members::<ViewerApp<Process3dViewer>, semio_s_artifact_stdio_semio::SemioMembers>(viewer_manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()));
    ::semio_framework_async::poll::resolve_ready(PluginApp::bind_instance_id(&mut app, meta("local").instance_id));
    ViewerFixture(app, scope)
}

fn settle_archive<PA: PluginApp>(app: &mut PA, scope: &mut OriginalFixtureScope, operation: u64, archive: protocol::DocumentArchivePack) -> protocol::DocumentArchiveLoadStatus {
    let fuel = OriginalFixtureCaller::turn_fuel();
    let grant = scope.cx().retained_grant();
    admit_document_archive_load(app, operation, archive, scope.cx()).expect("archive admission");
    for _ in 0..1_000_000 {
        fixture_renew_turn(scope.cx(), fuel, grant).expect("archive caller renewal");
        let polled = ::semio_framework_async::poll::resolve_ready(PA::poll_document_archive_load(app, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx())).expect("archive status");
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            PA::acknowledge_document_archive_load(app, operation).expect("archive acknowledgement");
            return polled;
        }
        let _ = PA::maintenance_step(app, scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("archive maintenance step");
    }
    panic!("archive {operation} never reached a terminal state: {} / {}", PA::close_diagnostic(app), PA::document_load_diagnostic(app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance));
}

fn add_cut(app: &mut context::Process3dApp) {
    dispatch(app, Process3dCommand::AddStep(add_step::AddStep { measure: Some("cut".into()), machine_id: None, capability_id: None, position: None }));
}

fn history_document(app: &mut context::Process3dApp) {
    add_cut(app);
    add_cut(app);
    action(app, "commitCheckpoint", Some(&DslValue::from(&serde_json::json!({ "message": "after two cuts" }))));
    add_cut(app);
    action(app, "createAlternative", Some(&DslValue::from(&serde_json::json!({ "name": "Second line" }))));
    add_cut(app);
}

fn export(app: &mut context::Process3dApp) -> protocol::DocumentArchivePack {
    ::semio_framework_async::poll::resolve_ready(PluginApp::document_archive(&app.0)).expect("the open document exports as a framework archive")
}

//#region 🕰️HistoryArchiveDoor
/// 🕰️ LAW: switching to the viewer role restores a document with commits, a checkpoint and an alternative — the viewer installs the same replay preparation as the editor — and shows the editor's document.
#[test]
fn the_viewer_role_restores_a_document_carrying_history() {
    let mut editor = context::app_with_registry();
    history_document(&mut editor);
    let expected = editor.snapshot().expect("editor snapshot");
    assert!(expected.step_payloads.len() > 4, "the history document carries added steps");
    let archive = export(&mut editor);
    let mut viewer = fresh_viewer();
    let status = settle_archive(&mut viewer.0, &mut viewer.1, 81, archive);
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    let shown = viewer.0.snapshot().expect("viewer snapshot");
    assert_eq!(shown.step_payloads, expected.step_payloads, "the viewer shows exactly the edited document");
    assert_eq!(shown.stock_solid.child_id, expected.stock_solid.child_id);
}

/// 📥️ LAW: Import Document of an archive exported with history settles in a fresh editor with the identical document and the identical re-exported history.
#[test]
fn import_document_of_an_archive_with_history_settles_with_identical_history() {
    let mut source = context::app_with_registry();
    history_document(&mut source);
    let expected = source.snapshot().expect("source snapshot");
    let archive = export(&mut source);
    let reference = (archive.parent_pack.clone(), archive.parent_spr.clone());
    let mut target = context::unseeded_app_with_registry();
    let status = settle_archive(&mut target.0, &mut target.1, 82, archive);
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    let loaded = target.snapshot().expect("target snapshot");
    assert_eq!(loaded.step_payloads, expected.step_payloads, "the imported document equals the exported one");
    let again = export(&mut target);
    assert_eq!((again.parent_pack, again.parent_spr), reference, "the imported document re-exports the identical history");
}
/// 📤️ LAW: a document carrying checkpoints, an alternative, edits, undo/redo and a revert exports as a framework archive that a fresh editor restores with the identical history — the export never refuses for want of ownership budget.
#[test]
fn a_document_with_checkpoints_alternatives_edits_and_reverts_exports_and_restores_identically() {
    let mut source = context::app_with_registry();
    history_document(&mut source);
    action(&mut source, "undo", None);
    action(&mut source, "redo", None);
    export(&mut source);
    action(&mut source, "revertToCommand", Some(&DslValue::from(&serde_json::json!({ "entrySeq": 2 }))));
    add_cut(&mut source);
    action(&mut source, "commitCheckpoint", Some(&DslValue::from(&serde_json::json!({ "message": "after the revert" }))));
    let expected = source.snapshot().expect("source snapshot");
    let archive = export(&mut source);
    let reference = (archive.parent_pack.clone(), archive.parent_spr.clone());
    let mut target = context::unseeded_app_with_registry();
    let status = settle_archive(&mut target.0, &mut target.1, 83, archive);
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    assert_eq!(target.snapshot().expect("target snapshot").step_payloads, expected.step_payloads);
    let again = export(&mut target);
    assert_eq!((again.parent_pack, again.parent_spr), reference, "the restored document re-exports the identical history");
}
fn after_history(verb: &str, args: Option<serde_json::Value>) {
    let mut app = context::app_with_registry();
    history_document(&mut app);
    action(&mut app, verb, args.map(|value| DslValue::from(&value)).as_ref());
    export(&mut app);
}

/// ↩️ LAW: every framework history verb answers over a document that already carries checkpoints, an alternative and edits.
#[test]
fn undo_answers_over_a_document_carrying_history() {
    after_history("undo", None);
}

#[test]
fn redo_answers_over_a_document_carrying_history() {
    after_history("redo", None);
}

#[test]
fn revert_to_command_answers_over_a_document_carrying_history() {
    after_history("revertToCommand", Some(serde_json::json!({ "entrySeq": 2 })));
}
//#endregion 🕰️HistoryArchiveDoor
