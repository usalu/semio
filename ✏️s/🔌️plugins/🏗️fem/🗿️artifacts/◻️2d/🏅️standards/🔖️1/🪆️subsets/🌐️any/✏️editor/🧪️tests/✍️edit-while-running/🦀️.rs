//! ✍️ A mesh or analysis edit made while an analysis or an adaptive loop runs is always accepted as an event: it supersedes the running job through the cancellation lane and the new revision's analysis runs on the new values. The twin of the FEM 3D laws.

use super::*;
use crate::context::dispatch_outcome;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::patch_load::PatchLoad;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::set_mesh_settings::SetMeshSettings;
use semio_s_artifact_fem_2d_editor_panels::editor::fem2d::panels::mesh as mesh_panel;

const ADAPTIVE_ROUNDS: usize = 3000;

fn mesh(field: &str, value: &str) -> Fem2dCommand {
    Fem2dCommand::SetMeshSettings(SetMeshSettings { field: Some(field.into()), value: Some(value.into()), ..Default::default() })
}

fn load(value: &str) -> Fem2dCommand {
    Fem2dCommand::PatchLoad(PatchLoad { id: "scope:1:4:load4:dead2:l5".into(), field: "pressure".into(), value: value.into() })
}

async fn run_until(app: &mut Fem2dApp, drivers: &mut Drivers, seen: &mut Vec<String>, rounds: usize, done: impl Fn(&Drivers, &[String]) -> bool) {
    for _ in 0..rounds {
        let _ = pump_host_inner(app, drivers, 1, false, &mut 0, seen, true).await;
        if done(drivers, seen) { return; }
    }
    panic!("the host did not reach the awaited state within {rounds} rounds: {seen:?}");
}

async fn settle(app: &mut Fem2dApp, drivers: &mut Drivers, seen: &mut Vec<String>, why: &str) -> String {
    let mut json = String::new();
    for _ in 0..ADAPTIVE_ROUNDS / 25 {
        json = pump_host_inner(app, drivers, 25, false, &mut 0, seen, true).await;
        if settled(&json) && drivers.is_empty() && !semio_plugin::PluginApp::has_pending_typed_operations(&app.0) { return json; }
    }
    let left = drivers.len();
    drain(drivers);
    panic!("{why}: the results did not settle within {ADAPTIVE_ROUNDS} rounds (jobs left {left}): {}", json.chars().take(600).collect::<String>());
}

fn mounted(seen: &[String]) -> usize {
    seen.iter().filter(|entry| entry.starts_with("mounted:")).count()
}

/// 🧠️ LAW: the target error and the iteration count typed while the adaptive loop runs are accepted at once, the running loop is cancelled and the new loop runs with the new values: its history ends inside the new pass limit and reports the new target.
#[semio_framework_async_macros::async_test]
async fn the_adaptive_target_and_iterations_edited_while_the_loop_runs_restart_it_on_the_new_values_2d() {
    let mut app = fem2d_app();
    let mut drivers = HashMap::new();
    let mut seen = Vec::new();
    settle(&mut app, &mut drivers, &mut seen, "the initial solve").await;
    assert_eq!(dispatch_outcome(&mut app, mesh("adaptive.targetError", "0.5")).await, Ok(()));
    assert_eq!(dispatch_outcome(&mut app, mesh("adaptive.maxIterations", "6")).await, Ok(()));
    assert_eq!(dispatch_outcome(&mut app, mesh("adaptive.enabled", "true")).await, Ok(()));
    let before = mounted(&seen);
    run_until(&mut app, &mut drivers, &mut seen, ADAPTIVE_ROUNDS, |drivers, seen| mounted(seen) > before && !drivers.is_empty()).await;
    let _ = pump_host_inner(&mut app, &mut drivers, 40, false, &mut 0, &mut seen, true).await;
    let running: Vec<u64> = drivers.keys().copied().collect();
    assert!(!running.is_empty(), "the adaptive loop is in flight when the edit lands");
    let started = mounted(&seen);
    assert_eq!(dispatch_outcome(&mut app, mesh("adaptive.targetError", "25")).await, Ok(()), "the target error is accepted while the loop runs");
    assert_eq!(dispatch_outcome(&mut app, mesh("adaptive.maxIterations", "2")).await, Ok(()), "the iteration count is accepted while the loop runs");
    let mesh_settings = app.snapshot_ref().mesh.clone().expect("the mesh settings");
    assert_eq!((mesh_settings.adaptive.target_error, mesh_settings.adaptive.max_iterations), (25.0, 2));
    let json = settle(&mut app, &mut drivers, &mut seen, "the restarted loop").await;
    assert!(mounted(&seen) > started, "a new analysis starts for the new revision: {seen:?}");
    assert!(running.iter().all(|job| !drivers.contains_key(job)), "the superseded loop is cancelled and retired");
    assert!(settled(&json));
    let panel = render(&mut app, mesh_panel::BODY_KEY);
    assert!(panel.contains("25 %"), "the new loop reports the new target: {panel}");
    assert!(!panel.contains("/6") && panel.contains("/2"), "the new loop runs inside the new pass limit: {panel}");
    drain(&mut drivers);
}

/// 🧠️ LAW: a load edited while the static solve runs supersedes it: the results settle on the new load and equal those of a document that carried the new load from the start.
#[semio_framework_async_macros::async_test]
async fn a_load_edited_while_the_static_solve_runs_settles_on_the_new_load_2d() {
    let reference = {
        let mut app = fem2d_app();
        let mut drivers = HashMap::new();
        let mut seen = Vec::new();
        assert_eq!(dispatch_outcome(&mut app, load("30000")).await, Ok(()));
        settle(&mut app, &mut drivers, &mut seen, "the reference solve").await
    };
    let mut app = fem2d_app();
    let mut drivers = HashMap::new();
    let mut seen = Vec::new();
    let baseline = settle(&mut app, &mut drivers, &mut seen, "the baseline solve").await;
    assert_ne!(baseline, reference, "the load changes the results");
    assert_eq!(dispatch_outcome(&mut app, load("15000")).await, Ok(()));
    run_until(&mut app, &mut drivers, &mut seen, ADAPTIVE_ROUNDS, |drivers, _| !drivers.is_empty()).await;
    let _ = pump_host_inner(&mut app, &mut drivers, 10, false, &mut 0, &mut seen, true).await;
    let running: Vec<u64> = drivers.keys().copied().collect();
    assert!(!running.is_empty(), "the static solve is in flight when the second edit lands");
    assert_eq!(dispatch_outcome(&mut app, load("30000")).await, Ok(()), "the load is accepted while the solve runs");
    let json = settle(&mut app, &mut drivers, &mut seen, "the re-solve").await;
    assert!(running.iter().all(|job| !drivers.contains_key(job)), "the superseded solve is cancelled and retired");
    assert_eq!(json, reference, "the results reflect the new load");
}

/// 🧠️ LAW: the target error and the iteration count typed back to back while the loop runs (both typed operations in flight at once, published between the host rounds of the running job) are both accepted, supersede the loop once per revision and settle on the last values.
#[semio_framework_async_macros::async_test]
async fn overlapping_target_and_iteration_edits_over_the_running_loop_settle_on_the_last_values_2d() {
    let mut app = fem2d_app();
    let mut drivers = HashMap::new();
    let mut seen = Vec::new();
    settle(&mut app, &mut drivers, &mut seen, "the initial solve").await;
    for command in [mesh("adaptive.targetError", "0.5"), mesh("adaptive.maxIterations", "6"), mesh("adaptive.enabled", "true")] {
        assert_eq!(dispatch_outcome(&mut app, command).await, Ok(()));
    }
    let before = mounted(&seen);
    run_until(&mut app, &mut drivers, &mut seen, ADAPTIVE_ROUNDS, |drivers, seen| mounted(seen) > before && !drivers.is_empty()).await;
    let _ = pump_host_inner(&mut app, &mut drivers, 40, false, &mut 0, &mut seen, true).await;
    let running: Vec<u64> = drivers.keys().copied().collect();
    assert!(!running.is_empty(), "the adaptive loop is in flight when the edits land");
    crate::context::dispatch_unsettled(&mut app, mesh("adaptive.targetError", "25")).await;
    crate::context::dispatch_unsettled(&mut app, mesh("adaptive.maxIterations", "2")).await;
    for _ in 0..ADAPTIVE_ROUNDS {
        let _ = pump_host_inner(&mut app, &mut drivers, 1, false, &mut 0, &mut seen, true).await;
        if app.snapshot_ref().mesh.as_ref().is_some_and(|mesh| (mesh.adaptive.target_error, mesh.adaptive.max_iterations) == (25.0, 2)) { break; }
    }
    let mesh_settings = app.snapshot_ref().mesh.clone().expect("the mesh settings");
    assert_eq!((mesh_settings.adaptive.target_error, mesh_settings.adaptive.max_iterations), (25.0, 2), "both overlapping edits are accepted while the loop runs");
    settle(&mut app, &mut drivers, &mut seen, "the restarted loop").await;
    assert!(running.iter().all(|job| !drivers.contains_key(job)), "the superseded loop is cancelled and retired");
    let panel = render(&mut app, mesh_panel::BODY_KEY);
    assert!(panel.contains("25 %") && !panel.contains("/6") && panel.contains("/2"), "the last loop runs on the last values: {panel}");
    drain(&mut drivers);
}
