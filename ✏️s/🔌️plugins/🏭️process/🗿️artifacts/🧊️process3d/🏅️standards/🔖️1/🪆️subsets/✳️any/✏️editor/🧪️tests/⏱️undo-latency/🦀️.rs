//! ⏱️ Undo latency: one edit on the 4-step demo document undoes, redoes and switches in a bounded number of host turns and bounded work.

extern crate semio_os_kernel as protocol;

use semio_s_artifact_process_process3d_harness as context;

use context::{unseeded_app_with_registry, Process3dApp};
use semio_framework::{kernel::Effect, DslValue};
use semio_plugin::artifact_app_laws::{admit_document_archive_load, arm_host_turn_fuel, dispatch_fixture_action, dispatch_original_fixture_command, fixture_renew_turn, meta, settle_registered_typed_operation_within, OriginalFixtureCaller};
use semio_plugin::{MountedOwnerPolicyV1, PluginApp};
use semio_s_artifact_process_process3d_commands::step::add_step;
use semio_s_artifact_process_process3d_editor::*;
use semio_s_artifact_process_process3d_kit::PROCESS3D_EXAMPLE_DEMO;

const BROWSER_SHARD_TURN_FUEL: u64 = 50_000_000;

//#region ⏱️Measure
#[derive(Debug, Clone)]
struct Phase {
    label: &'static str,
    wall_ms: u128,
    settle_turns: usize,
    host_turns: usize,
    work_units: u128,
    peak_turn_work: u128,
    copied_bytes: u64,
}

fn load_demo(app: &mut Process3dApp) {
    let result = context::action(app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_DEMO }))));
    let (pack, spr, origin) = result.requested_effects.into_iter().find_map(|effect| match effect { Effect::LoadOperationDocument { pack, spr, origin } => Some((pack, spr, origin)), _ => None }).expect("demo typed load effect");
    assert!(origin.receiver > 0 && origin.attempt > 0, "demo load retains its typed operation origin");
    let operation = 91_u64;
    let fuel = OriginalFixtureCaller::turn_fuel();
    let grant = app.1.cx().retained_grant();
    admit_document_archive_load(&mut app.0, operation, protocol::DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
    for _ in 0..1_000_000 {
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renewal");
        let polled = ::semio_framework_async::poll::resolve_ready(PluginApp::poll_document_archive_load(&mut app.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("archive status");
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            PluginApp::acknowledge_document_archive_load(&mut app.0, operation).expect("ack");
            assert_eq!(polled.state, protocol::DocumentArchiveLoadState::Ready);
            return;
        }
        let _ = PluginApp::maintenance_step(&mut app.0, app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("maintenance");
    }
    panic!("demo archive never settled");
}

fn measure(app: &mut Process3dApp, label: &'static str, drive: impl FnOnce(&mut Process3dApp)) -> Phase {
    let fuel = arm_host_turn_fuel(BROWSER_SHARD_TURN_FUEL);
    let work_before = app.1.cx().original_work_units_spent();
    let copied_before = app.1.cx().retained_progress().copied_bytes as u64;
    let started = std::time::Instant::now();
    drive(app);
    fuel.settle(app.1.cx());
    let phase = Phase { label, wall_ms: started.elapsed().as_millis(), settle_turns: 0, host_turns: fuel.turns(), work_units: app.1.cx().original_work_units_spent() - work_before, peak_turn_work: fuel.peak_turn_work(), copied_bytes: app.1.cx().retained_progress().copied_bytes as u64 - copied_before };
    eprintln!("[BENCH] {phase:?}");
    phase
}

fn settle(app: &mut Process3dApp) {
    ::semio_framework_async::poll::resolve_ready(settle_registered_typed_operation_within(&mut app.0, meta("local").instance_id, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), OriginalFixtureCaller::maximum_turns())).expect("settle");
}

fn history_verb(app: &mut Process3dApp, action: &str, args: Option<DslValue>) {
    let admitted = ::semio_framework_async::poll::resolve_ready(dispatch_fixture_action(&mut app.0, action, args, &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).unwrap_or_else(|fault| panic!("{action} admission: {fault:?}"));
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).unwrap_or_else(|fault| panic!("{action} reserved commit: {fault:?}"));
    settle(app);
}

fn add_cut_step(app: &mut Process3dApp) {
    let command = Process3dCommand::AddStep(add_step::AddStep { measure: Some("cut".into()), machine_id: None, capability_id: None, position: None });
    ::semio_framework_async::poll::resolve_ready(dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("dispatch");
    settle(app);
}
//#endregion ⏱️Measure

fn kernel_ms(app: &Process3dApp, label: &str) -> u128 {
    let snapshot = app.snapshot().expect("snapshot");
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(&snapshot);
    let started = std::time::Instant::now();
    let solid = semio_s_artifact_process_process3d_inferences::processed_mesh(&scene, None).expect("kernel replay").is_some();
    let wall_ms = started.elapsed().as_millis();
    eprintln!("[KERNEL] {label} steps={} shared_mesh_ms={wall_ms} solid={solid}", scene.steps.len());
    wall_ms
}

#[test]
fn undo_redo_of_one_edit_on_the_demo_document_is_bounded() {
    let mut app = unseeded_app_with_registry();
    let load = measure(&mut app, "load-demo", load_demo);
    let steps = app.snapshot().expect("snapshot").step_payloads.clone();
    let demo_kernel = kernel_ms(&app, "demo");
    let add = measure(&mut app, "add-step", add_cut_step);
    kernel_ms(&app, "added");
    let undo = measure(&mut app, "undo", |app| history_verb(app, "undo", None));
    assert_eq!(app.snapshot().expect("snapshot").step_payloads, steps, "undo restores the demo steps");
    let undone_kernel = kernel_ms(&app, "undone");
    assert!(undone_kernel * 5 <= demo_kernel.max(50), "undo reuses the memoized prefix: {undone_kernel} ms after {demo_kernel} ms cold");
    let redo = measure(&mut app, "redo", |app| history_verb(app, "redo", None));
    let redone_kernel = kernel_ms(&app, "redone");
    assert!(redone_kernel * 5 <= demo_kernel.max(50), "redo reuses the memoized output: {redone_kernel} ms after {demo_kernel} ms cold");
    let undo2 = measure(&mut app, "undo-again", |app| history_verb(app, "undo", None));
    eprintln!("[BENCH-SUMMARY] load={load:?}\nadd={add:?}\nundo={undo:?}\nredo={redo:?}\nundo2={undo2:?}");
}
