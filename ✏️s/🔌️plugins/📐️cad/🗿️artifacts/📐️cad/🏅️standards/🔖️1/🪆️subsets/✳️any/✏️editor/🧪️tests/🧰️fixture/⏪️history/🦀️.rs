//! ⏪️ The cad history fixture library: the framework history-edit, reload and child-history acceptance laws and the undo/redo drivers, instantiated ONCE for `EditorApp<CadPlayApp>` behind non-generic `#[inline(never)]` functions, so that the suite executable that runs them (and no other) links them without monomorphising them.

use semio_plugin::app::ArtifactEditor;
use semio_plugin_testing_acceptance as acceptance;
use semio_s_artifact_cad_cad_editor::{CadCommand, CadPlayApp};
use semio_s_artifact_cad_cad_editor_fixture_dispatch::{cad_app_manifest_for_tests, CadApp, Erased};

type Identity<'a> = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'a>;
type Cx<'a> = semio_framework_job::StepContext<'a>;
type Editor = acceptance::__EditorApp<CadPlayApp>;
type Members = <CadPlayApp as ArtifactEditor>::Members;

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(core::env!("CARGO_MANIFEST_DIR")).join("../../../../../..")
}

/// ⏮️ LAW (design §16.3): a representative editable leaf of the cad editor is edited in history end to end.
#[inline(never)]
pub fn history_edits_end_to_end() {
    let examples = <CadPlayApp as ArtifactEditor>::examples();
    let summary = acceptance::block_on_acceptance(acceptance::assert_history_edits_end_to_end::<Editor, Members>("cad", cad_app_manifest_for_tests, &fixtures(), &examples));
    println!("[history-edit-acceptance] {summary}");
}

/// ⚔️ LAW (design §23.2): a conflict a history edit of the cad editor causes downstream is classified, named and resolved end to end.
#[inline(never)]
pub fn conflict_history_edits_end_to_end() {
    let examples = <CadPlayApp as ArtifactEditor>::examples();
    let summary = acceptance::block_on_acceptance(acceptance::assert_history_conflicts_resolve::<Editor, Members>("cad", cad_app_manifest_for_tests, &fixtures(), &examples));
    println!("[history-edit-cascade] {summary}");
}

/// 🧯️ LAW: closing the cad editor mid undo, with the reserved route pending and with its commit queued, retires every commit's metadata.
#[inline(never)]
pub fn closes_mid_reserved_commit() {
    acceptance::block_on_acceptance(acceptance::assert_closes_mid_reserved_commit::<Editor, Members>("cad", cad_app_manifest_for_tests, &fixtures()));
}

/// ⛓️ LAW (design §16.3): every document leaf payload schema of the cad editor resolves through the runtime resolver.
#[inline(never)]
pub fn history_edit_inputs_resolve() {
    let (leaves, withdraw_only) = acceptance::block_on_acceptance(acceptance::assert_input_schemas_resolve::<Editor, Members>("cad", cad_app_manifest_for_tests, &fixtures()));
    println!("[history-edit-inputs] cad: {leaves} leaf payload schema(s) resolve, {withdraw_only} withdraw-only leaf(s) not judged");
}

/// 💾️ LAW (design §20.15): every document the cad editor ships, and a history edit on it, survives save then fresh load.
#[inline(never)]
pub fn documents_reload_identically() {
    let examples = <CadPlayApp as ArtifactEditor>::examples();
    let summary = acceptance::block_on_acceptance(acceptance::assert_documents_reload_identically::<Editor, Members>("cad", cad_app_manifest_for_tests, &fixtures(), &examples));
    println!("[documents-reload] cad: {summary}");
}

/// 🍼️ LAW (design §12, §20.15): a child-lane mutation of the cad editor is edited in history end to end on its member store.
#[inline(never)]
pub fn child_history_edits_end_to_end() {
    let seed = [("translateSelection", r#"{"objectIds":["object-hexagonal-cut-concrete-forest-left"],"dx":1.5,"dy":0.0,"dz":0.0}"#)];
    let summary = acceptance::block_on_acceptance(acceptance::assert_child_history_edits_end_to_end::<Editor, Members>("cad", cad_app_manifest_for_tests, &seed));
    println!("[child-history-edit] {summary}");
}

/// 🔁️ [`semio_plugin::artifact_app_laws::settle_history_verb`] for the cad app, instantiated once here.
#[inline(never)]
pub fn settle_history_verb<'a>(app: &'a mut CadApp, action: &'a str, receiver: u32, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>) -> Erased<'a, ()> {
    Box::pin(semio_plugin::artifact_app_laws::settle_history_verb(app, action, receiver, mounted_policy, identity, cx))
}

/// ↩️ [`semio_plugin::artifact_app_laws::assert_undo_redo_round_trip`] for the cad app with a count probe, instantiated once here.
#[inline(never)]
pub fn assert_undo_redo_round_trip<'a>(app: &'a mut CadApp, command: CadCommand, probe: &'a dyn Fn(&CadApp) -> usize, before: usize, after: usize, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>) -> Erased<'a, ()> {
    Box::pin(semio_plugin::artifact_app_laws::assert_undo_redo_round_trip(app, command, probe, before, after, mounted_policy, identity, cx))
}
