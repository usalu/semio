//! ✍️ A mesh or analysis edit made while an analysis or an adaptive loop runs is always accepted as an event: it supersedes the running job through the cancellation lane and the new revision's analysis runs on the new values. The twin of the FEM 2D laws.

use super::*;
use crate::context::dispatch_unsettled;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_load::PatchLoad;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_mesh_settings::SetMeshSettings;
use semio_s_artifact_fem_3d_editor_panels::editor::fem3d::panels::mesh as mesh_panel;

type Drivers = HashMap<u64, semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver>;

const CHUNKS: usize = 400;

fn mesh(field: &str, value: &str) -> Fem3dCommand {
    Fem3dCommand::SetMeshSettings(SetMeshSettings { field: Some(field.into()), value: Some(value.into()), ..Default::default() })
}

fn load(app: &Fem3dApp, value: &str) -> Fem3dCommand {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{load_id, FemLoad};
    let snapshot = app.snapshot().expect("snapshot");
    let (case, load, field) = snapshot.load_cases.iter().find_map(|case| case.loads.iter().find_map(|load| match load { FemLoad::Nodal { .. } => Some((case, load, "value")), FemLoad::MemberUdl { .. } => Some((case, load, "wz")), _ => None })).unwrap_or_else(|| panic!("a nodal or member load in {:?}", snapshot.load_cases));
    Fem3dCommand::PatchLoad(PatchLoad { id: semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_load_target(&case.id, load_id(load)).unwrap(), field: field.into(), value: value.into() })
}

async fn edit(app: &mut Fem3dApp, drivers: &mut Drivers, seen: &mut Vec<String>, command: Fem3dCommand, rounds: usize) {
    dispatch_unsettled(app, command).await;
    let _ = pump_results_host(app, drivers, rounds, &mut 0, seen).await;
}

async fn settle(app: &mut Fem3dApp, drivers: &mut Drivers, seen: &mut Vec<String>, why: &str) -> String {
    let started = std::time::Instant::now();
    for _ in 0..CHUNKS {
        let json = pump_results_host(app, drivers, 200, &mut 0, seen).await;
        let pending = ["Preparing", "queued", "Solving", "Generating", "Assembling", "Computing"].iter().any(|word| json.contains(word));
        if !pending && drivers.is_empty() && !semio_plugin::PluginApp::has_pending_typed_operations(&app.0) { return json; }
        assert!(started.elapsed() < std::time::Duration::from_secs(1500), "{why}: the results did not settle in time");
    }
    drain_results(drivers);
    panic!("{why}: the results did not settle");
}

/// 🧠️ LAW: the target error and the iteration count typed while the adaptive loop runs are accepted at once, the running loop is cancelled and the new loop runs with the new values: its history ends inside the new pass limit and reports the new target.
#[semio_framework_async_macros::async_test]
async fn the_adaptive_target_and_iterations_edited_while_the_loop_runs_restart_it_on_the_new_values_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let mut seen = Vec::new();
    settle(&mut app, &mut drivers, &mut seen, "the initial solve").await;
    dispatch_unsettled(&mut app, Fem3dCommand::SetMeshSettings(SetMeshSettings { adaptive_enabled: Some(true), target_error: Some(0.5), adaptive_iterations: Some(6), ..Default::default() })).await;
    let _ = pump_results_host(&mut app, &mut drivers, 60, &mut 0, &mut seen).await;
    let running: Vec<u64> = drivers.keys().copied().collect();
    assert!(!running.is_empty(), "the adaptive loop is in flight when the edit lands");
    let started = seen.iter().filter(|entry| entry.starts_with("spawn:")).count();
    dispatch_unsettled(&mut app, mesh("adaptive.targetError", "25")).await;
    dispatch_unsettled(&mut app, mesh("adaptive.maxIterations", "2")).await;
    let _ = pump_results_host(&mut app, &mut drivers, 20, &mut 0, &mut seen).await;
    let mesh_settings = app.snapshot().expect("snapshot").mesh.clone().expect("the mesh settings");
    assert_eq!((mesh_settings.adaptive.target_error, mesh_settings.adaptive.max_iterations), (25.0, 2), "both edits are accepted while the loop runs");
    settle(&mut app, &mut drivers, &mut seen, "the restarted loop").await;
    assert!(seen.iter().filter(|entry| entry.starts_with("spawn:")).count() > started, "a new analysis starts for the new revision: {seen:?}");
    assert!(running.iter().all(|job| !drivers.contains_key(job)), "the superseded loop is cancelled and retired");
    let panel = render_body(&mut app, mesh_panel::BODY_KEY);
    assert!(panel.contains("25 %"), "the new loop reports the new target: {panel}");
    assert!(!panel.contains("/6") && panel.contains("/2"), "the new loop runs inside the new pass limit: {panel}");
    drain_results(&mut drivers);
}

/// 🧠️ LAW: a load edited while the static solve runs is accepted, supersedes the solve (its job is cancelled and retired, a new one starts for the new revision) and the results settle on the document that carries the new load. The 3D results scene is not numeric, so the law reads the document, the job ledger and the settled caption.
#[semio_framework_async_macros::async_test]
async fn a_load_edited_while_the_static_solve_runs_settles_on_the_new_load_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let mut seen = Vec::new();
    settle(&mut app, &mut drivers, &mut seen, "the baseline solve").await;
    let command = load(&app, "-12345");
    edit(&mut app, &mut drivers, &mut seen, command, 1).await;
    for _ in 0..200 {
        if !drivers.is_empty() { break; }
        let _ = pump_results_host(&mut app, &mut drivers, 1, &mut 0, &mut seen).await;
    }
    let _ = pump_results_host(&mut app, &mut drivers, 3, &mut 0, &mut seen).await;
    let running: Vec<u64> = drivers.keys().copied().collect();
    assert!(!running.is_empty(), "the static solve is in flight when the second edit lands");
    let started = seen.iter().filter(|entry| entry.starts_with("spawn:")).count();
    let command = load(&app, "-54321");
    dispatch_unsettled(&mut app, command).await;
    let json = settle(&mut app, &mut drivers, &mut seen, "the re-solve").await;
    assert!(running.iter().all(|job| !drivers.contains_key(job)), "the superseded solve is cancelled and retired");
    assert!(seen.iter().filter(|entry| entry.starts_with("spawn:")).count() > started, "a new solve starts for the new revision: {seen:?}");
    let snapshot = app.snapshot().expect("snapshot");
    let dof = snapshot.load_cases.iter().flat_map(|case| case.loads.iter()).map(|load| format!("{load:?}")).collect::<String>();
    assert!(dof.contains("-54321"), "the document carries the last load edit: {dof}");
    assert!(json.contains("Case: dead") && !json.contains("Preparing") && !json.contains("queued"), "the results settle: {json}");
}

/// 🧠️ LAW: the Enabled toggle, the target error and the iteration count typed while the INITIAL analysis of the document runs (the first thing a user does after opening the Demo) are accepted and stay in the document, the initial analysis is superseded and the new analysis runs the adaptive loop on the typed values.
#[semio_framework_async_macros::async_test]
async fn the_mesh_settings_typed_during_the_initial_analysis_are_accepted_and_applied_3d() {
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    let mut seen = Vec::new();
    for _ in 0..200 {
        let _ = pump_results_host(&mut app, &mut drivers, 1, &mut 0, &mut seen).await;
        if !drivers.is_empty() { break; }
    }
    let _ = pump_results_host(&mut app, &mut drivers, 3, &mut 0, &mut seen).await;
    let running: Vec<u64> = drivers.keys().copied().collect();
    assert!(!running.is_empty(), "the initial analysis is in flight when the edits land");
    dispatch_unsettled(&mut app, mesh("adaptive.enabled", "true")).await;
    dispatch_unsettled(&mut app, mesh("adaptive.targetError", "1")).await;
    dispatch_unsettled(&mut app, mesh("adaptive.maxIterations", "2")).await;
    for _ in 0..40 {
        let _ = pump_results_host(&mut app, &mut drivers, 1, &mut 0, &mut seen).await;
        let adaptive = app.snapshot().expect("snapshot").mesh.clone().map(|mesh| mesh.adaptive);
        assert!(adaptive.as_ref().is_none_or(|adaptive| adaptive.target_error == 5.0 || adaptive.target_error == 1.0), "no edit snaps back: {adaptive:?}");
    }
    let adaptive = app.snapshot().expect("snapshot").mesh.clone().expect("the mesh settings").adaptive;
    assert_eq!((adaptive.enabled, adaptive.target_error, adaptive.max_iterations), (true, 1.0, 2), "every edit typed during the initial analysis is applied");
    settle(&mut app, &mut drivers, &mut seen, "the adaptive restart").await;
    assert!(running.iter().all(|job| !drivers.contains_key(job)));
    let panel = render_body(&mut app, mesh_panel::BODY_KEY);
    assert!(panel.contains("1 %") && panel.contains("/2"), "the adaptive loop ran on the typed values: {panel}");
    drain_results(&mut drivers);
}
