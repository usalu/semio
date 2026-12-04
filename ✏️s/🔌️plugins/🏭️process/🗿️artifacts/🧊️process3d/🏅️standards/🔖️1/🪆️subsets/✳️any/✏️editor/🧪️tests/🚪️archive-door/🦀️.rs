//! 🚪️ Process3d member-less example archive door: every registered example loads through the host's document archive door.

extern crate semio_os_kernel as protocol;

use semio_s_artifact_process_process3d_harness as context;

use context::action;
use pack::snapshot::ArtifactPack;
use semio_framework::{kernel::Effect, DslValue};
use semio_plugin::PluginApp;
use semio_s_artifact_process_process3d_kit::{PROCESS3D_EXAMPLE_CONCRETE_FOREST, PROCESS3D_EXAMPLE_PLATE, PROCESS3D_EXAMPLE_DEMO};
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;

//#region 🚪️ExampleArchiveDoor
/// 🚪️ Settles one member-less archive load exactly the way the react shell's `loadDocumentPair` does.
fn settle_member_less_archive(app: &mut context::Process3dApp, operation: u64, parent_pack: Vec<u8>, parent_spr: Vec<u8>) -> protocol::DocumentArchiveLoadStatus {
    use semio_plugin::artifact_app_laws::{OriginalFixtureCaller, admit_document_archive_load, fixture_renew_turn};
    let fuel = OriginalFixtureCaller::turn_fuel();
    let grant = app.1.cx().retained_grant();
    admit_document_archive_load(&mut app.0, operation, protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
    for _ in 0..1_000_000 {
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("archive caller renewal");
        let polled = ::semio_framework_async::poll::resolve_ready(PluginApp::poll_document_archive_load(&mut app.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("archive status");
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            PluginApp::acknowledge_document_archive_load(&mut app.0, operation).expect("archive acknowledgement");
            return polled;
        }
        let _ = PluginApp::maintenance_step(&mut app.0, app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("archive maintenance step");
    }
    panic!("archive {operation} never reached a terminal state: {} / {}", PluginApp::close_diagnostic(&app.0), PluginApp::document_load_diagnostic(&app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance));
}

/// 🔁️ Settles the declared example action and returns its mounted document load.
fn published_example_load(app: &mut context::Process3dApp, example: &str) -> (Vec<u8>, Vec<u8>) {
    let instance = semio_plugin::artifact_app_laws::meta("local").instance_id;
    let mut effects = action(app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": example })))).requested_effects;
    assert_eq!(effects.len(), 1, "{example}: expected one operation document load");
    let Some(Effect::LoadOperationDocument { pack, spr, origin }) = effects.pop() else {
        panic!("{example}: expected a mounted document load");
    };
    assert_eq!(origin.receiver, instance, "{example}: load belongs to the mounted instance");
    assert!(origin.attempt > 0, "{example}: load retains its operation attempt");
    (pack, spr)
}

/// 📤️ LAW: every registered example loads through the host's document archive door — `setActiveExample`
/// publishes `Effect::LoadOperationDocument`, the shell hands its pack/spr back with no members, and the
/// app's `genesis_child_pack` must complete the composed roster so the ownership closure is not
/// `Incomplete` (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP).
#[test]
fn every_example_loads_through_the_member_less_archive_door() {
    for (operation, example) in [(71_u64, PROCESS3D_EXAMPLE_DEMO), (72, PROCESS3D_EXAMPLE_PLATE), (73, PROCESS3D_EXAMPLE_CONCRETE_FOREST)] {
        let mut app = context::unseeded_app_with_registry();
        let (pack, spr) = published_example_load(&mut app, example);
        let expected = <Process3dSnapshot as ArtifactPack>::decode_pack(&pack).expect("example pack decodes");
        let status = settle_member_less_archive(&mut app, operation, pack, spr);
        assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{example}: {}", String::from_utf8_lossy(&status.fault));
        let loaded = app.snapshot().expect("loaded snapshot");
        assert_eq!(loaded.stock_solid.child_id, expected.stock_solid.child_id, "{example}: the example replaced the boot document");
        assert_eq!(loaded.step_payloads, expected.step_payloads, "{example}: the example's steps are live");
    }
}

/// 👶️ LAW: every shipped example is CANONICAL — its composed-child handles are exactly the
/// content-addressed ids `process_working_scene_to_snapshot` mints from its own inline records today.
/// `genesis_process3d_child_pack` re-derives each `toolSolids` id from the step's solid, so a fixture
/// minted under an older B-Rep serialization names children genesis can no longer derive: the timber
/// and plate fixtures had drifted, and the member-less archive load of timber closed `Incomplete`
/// (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP). Regenerate with `print_dsl` of the remint.
#[test]
fn every_example_fixture_carries_its_canonical_child_handles() {
    for (example, document) in [(PROCESS3D_EXAMPLE_DEMO, semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document()), (PROCESS3D_EXAMPLE_PLATE, semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::plate_document()), (PROCESS3D_EXAMPLE_CONCRETE_FOREST, semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::concrete_forest_document())] {
        let reminted = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(&document), document.workshop.clone());
        assert_eq!(document.stock_solid, reminted.stock_solid, "{example}: stale stockSolid handle");
        assert_eq!(document.steps, reminted.steps, "{example}: stale steps handle");
        assert_eq!(document.tool_solids, reminted.tool_solids, "{example}: stale toolSolids handles");
        assert_eq!(document, reminted, "{example}: the fixture is exactly its own remint");
    }
}
//#endregion 🚪️ExampleArchiveDoor

/// 🚪️ The mounted setSnapshot route publishes its document load and installs it through the archive door.
#[test]
fn set_snapshot_loads_through_the_member_less_archive_door() {
    let vector: serde_json::Value = serde_json::from_str(include_str!("snapshot-load.json")).unwrap();
    let expected = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::plate_document();
    assert_eq!(expected.stock_id, vector["stockId"].as_str().unwrap());
    assert_eq!(expected.stock_label, vector["stockLabel"].as_str().unwrap());
    assert_eq!(expected.step_payloads.iter().map(|step| step.id.as_str()).collect::<Vec<_>>(), vector["stepIds"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>());
    let json = semio_framework_pack_json::to_json_string(&expected);
    let mut app = context::unseeded_app_with_registry();
    let before = app.snapshot().expect("boot snapshot");
    assert_ne!(before, expected);
    let mut effects = action(&mut app, "setSnapshot", Some(&DslValue::from(&serde_json::json!({ "json": json })))).requested_effects;
    assert_eq!(effects.len(), 1);
    let Some(Effect::LoadOperationDocument { pack, spr, origin }) = effects.pop() else { panic!("setSnapshot must publish a document load") };
    assert_eq!(origin.receiver, semio_plugin::artifact_app_laws::meta("local").instance_id);
    assert!(origin.attempt > 0);
    assert_eq!(<Process3dSnapshot as ArtifactPack>::decode_pack(&pack).expect("snapshot pack"), expected);
    let status = settle_member_less_archive(&mut app, 74, pack, spr);
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    assert_eq!(app.snapshot().expect("installed snapshot"), expected);
}

/// 🛑️ A mounted Editor refuses a stale cancel and cancels its own pending Add Step before publication.
#[test]
fn editor_cancels_a_live_add_step_operation() {
    use semio_plugin::artifact_app_laws::{dispatch_fixture_action, dispatch_original_fixture_command, fixture_identity, meta, settle_registered_typed_operation, with_document_view};
    use semio_s_artifact_process_process3d_commands::step::add_step;
    use semio_s_artifact_process_process3d_editor::Process3dCommand;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut app = context::unseeded_app_with_registry();
    let mut identity = fixture_identity();
    let actor = meta("local");
    let before = ::semio_framework_async::poll::resolve_ready(with_document_view(&mut app.0, |view| view.snapshot.clone())).expect("Editor document");
    let cases: serde_json::Value = serde_json::from_str(include_str!("cancel-operation.json")).unwrap();
    let command = Process3dCommand::AddStep(add_step::AddStep { measure: Some("cut".into()), machine_id: None, capability_id: None, position: None });
    let admitted = ::semio_framework_async::poll::resolve_ready(dispatch_original_fixture_command(&mut app.0, &command, &actor, policy, &mut identity, app.1.cx())).expect("Add Step admission");
    let read = |key| admitted.output.get(key).and_then(semio_framework::DslValue::as_str).expect(key).parse::<u64>().expect(key);
    let operation = read("operationId");
    let generation = read("generation");
    assert!(app.has_pending_typed_operations());
    for case in cases.as_array().unwrap() {
        let offset = case["generationOffset"].as_u64().unwrap();
        let refused = case["refused"].as_bool().unwrap();
        let args = DslValue::from(&serde_json::json!({ "operationId": format!("{operation:016x}"), "generation": format!("{:016x}", generation.checked_add(offset).unwrap()) }));
        let result = ::semio_framework_async::poll::resolve_ready(dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args), &actor, &mut identity, app.1.cx(), policy.maintenance));
        assert_eq!(result.is_err(), refused);
        if refused { assert!(app.has_pending_typed_operations()); }
    }
    let settled = ::semio_framework_async::poll::resolve_ready(settle_registered_typed_operation(&mut app.0, actor.instance_id, policy, &mut identity, app.1.cx())).expect("cancel settlement");
    assert!(!app.has_pending_typed_operations());
    assert!(!settled.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
    let after = ::semio_framework_async::poll::resolve_ready(with_document_view(&mut app.0, |view| view.snapshot.clone())).expect("Editor document");
    assert_eq!(after, before);
}
