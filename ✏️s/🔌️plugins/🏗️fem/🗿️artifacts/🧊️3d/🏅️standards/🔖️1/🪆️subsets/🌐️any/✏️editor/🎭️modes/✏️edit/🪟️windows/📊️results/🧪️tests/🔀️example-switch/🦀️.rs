//! 🔀️ Laws of the example switch in the mounted 3D session: every result the House owns is retired when the active example changes, so the Demo solves in the memory the House freed and the heap never grows from switch to switch. The window drives the whole app, results window, session registry and numerical child, on the production job driver (release build for the House).

use super::*;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example::SetActiveExample;

fn live() -> isize { semio_framework_trace::retained_heap_bytes_on_this_thread() }

fn mib(bytes: isize) -> f64 { bytes as f64 / 1_048_576.0 }

async fn switch_to(app: &mut Fem3dApp, id: &str) {
    dispatch(app, Fem3dCommand::SetActiveExample(SetActiveExample { example_id: id.into() })).await;
}

async fn show(app: &mut Fem3dApp, mode: &str, case: Option<&str>) {
    let source_id = case.map(|case| semio_s_fem_analyses_model::encode_result_source_parts("loadCase", case).expect("case source"));
    dispatch(app, Fem3dCommand::SetResultDisplay(semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_result_display::SetResultDisplay { source_id, mode: mode.into(), mode_index: 0, field: None, value: None, window_id: None })).await;
}

/// 🧱️ Most host frames one outer round of [`pump_lean`] spends before it renders again.
const LEAN_ROUNDS_MAXIMUM: usize = 400_000;

/// 🔁️ Drives the mounted results jobs like [`pump_results`] but renders the results tree only when a frame can change what the session is asked for (once per outer round), never per job step: a House solve takes tens of thousands of steps and the fixture's render budget is a lifetime one. Answers the final frame.
async fn pump_lean(app: &mut Fem3dApp, drivers: &mut HashMap<u64, semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver>, outer_rounds: usize) -> String {
    use semio_plugin::reactor::jobs::registry_driver::RegistryJobDriver;
    let view = crate::context::view(FEM3D_WINDOW_RESULTS);
    let mut json = String::new();
    for _ in 0..outer_rounds {
        json = render_body(app, FEM3D_BODY_RESULTS);
        let (mut quiet, mut rounds) = (0usize, 0usize);
        while quiet < QUIET_FRAMES_TO_STOP && rounds < LEAN_ROUNDS_MAXIMUM {
            rounds += 1;
            if rounds % 5_000 == 0 { let caption = render_body(app, FEM3D_BODY_RESULTS); let caption = caption.split("\"type\":\"text\",\"value\":\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default().to_owned(); eprintln!("[WS42] {rounds} rounds, {} jobs, live {:.1} MiB, {caption}", drivers.len(), mib(live())); }
            let grant = app.1.cx().retained_grant();
            semio_plugin::artifact_app_laws::fixture_renew_turn(app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("renew turn");
            let effects = semio_plugin::PluginApp::pending_effects(&mut app.0, Some(&view), app.1.cx()).await.expect("pending effects").unwrap_or_default();
            let had_effects = !effects.is_empty();
            for effect in effects {
                match effect {
                    semio_plugin::Effect::SpawnJob { job, kind, input, .. } => { if drivers.contains_key(&job) { continue; } let mut driver = RegistryJobDriver::generous(job); driver.start(&kind, input, None).expect("job admission"); drivers.insert(job, driver); }
                    semio_plugin::Effect::CancelJob { job } => { if let Some(driver) = drivers.get_mut(&job) { driver.cancel().expect("job cancel"); } }
                    _ => {}
                }
            }
            let mut ended = Vec::new();
            for (job, driver) in drivers.iter_mut() { if !matches!(driver.step_with_fuel(HOST_FRAME_FUEL).expect("job step"), semio_plugin::reactor::jobs::JobStep::Running(_)) { ended.push(*job); } }
            for job in ended { drivers.remove(&job); }
            let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, crate::context::FEM3D_TEST_INSTANCE, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
            quiet = if !had_effects && drivers.is_empty() { quiet + 1 } else { 0 };
        }
        json = render_body(app, FEM3D_BODY_RESULTS);
        if !PENDING_CAPTIONS.iter().any(|word| json.contains(word)) { break; }
    }
    json
}

fn assert_settled(json: &str, what: &str) {
    assert!(!PENDING_CAPTIONS.iter().any(|word| json.contains(word)), "{what} settles: {json}");
}

/// 🧱️ Adds a solid of `size` metres square on the settled Demo, so its results own a mesh a few thousand tetrahedra large.
async fn add_slab(app: &mut Fem3dApp, size: f64, mesh_size: f64) {
    let material = app.snapshot().expect("snapshot").materials[0].id.as_str().to_owned();
    dispatch(app, Fem3dCommand::AddSolid(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_solid::AddSolid { name: None, outline: None, holes: None, x: 10.0, y: 0.0, width: size, depth: size, height: 1.0, material_id: material, base_z: None, layers: None, mesh_size: Some(mesh_size), axis: None })).await;
}

/// 📏️ One session: the Forest baseline, then the Demo with a slab solved Static, Modal and Buckling, then the Forest again, then the Demo again. Answers the live owner MiB after each step, relative to the thread's heap before the app.
async fn session(keep: bool, size: f64, mesh_size: f64) -> Vec<(&'static str, f64)> {
    #[allow(unused_unsafe)]
    unsafe { if keep { std::env::set_var("WS42_KEEP", "1") } else { std::env::remove_var("WS42_KEEP") } }
    let base = live();
    let mut readings = Vec::new();
    let mut app = fem3d_app();
    let mut drivers = HashMap::new();
    switch_to(&mut app, semio_s_artifact_fem_3d_io::examples::concrete_forest::ID).await;
    assert_settled(&pump_lean(&mut app, &mut drivers, 40).await, "the Forest");
    readings.push(("forest", mib(live() - base)));
    switch_to(&mut app, semio_s_artifact_fem_3d_io::examples::demo::ID).await;
    assert_settled(&pump_lean(&mut app, &mut drivers, 40).await, "the Demo");
    add_slab(&mut app, size, mesh_size).await;
    assert_settled(&pump_lean(&mut app, &mut drivers, 40).await, "the slab static solve");
    readings.push(("slab static", mib(live() - base)));
    show(&mut app, "modal", None).await;
    assert_settled(&pump_lean(&mut app, &mut drivers, 40).await, "the slab modal solve");
    readings.push(("slab modal", mib(live() - base)));
    show(&mut app, "buckling", Some("dead")).await;
    assert_settled(&pump_lean(&mut app, &mut drivers, 40).await, "the slab buckling solve");
    readings.push(("slab buckling", mib(live() - base)));
    switch_to(&mut app, semio_s_artifact_fem_3d_io::examples::concrete_forest::ID).await;
    assert_settled(&pump_lean(&mut app, &mut drivers, 40).await, "the Forest after the slab");
    readings.push(("forest after the slab", mib(live() - base)));
    for _ in 0..3 { let _ = pump_lean(&mut app, &mut drivers, 1).await; }
    readings.push(("forest after the slab, quiesced", mib(live() - base)));
    drop(app);
    readings.push(("closed", mib(live() - base)));
    readings
}

/// 📏️ Measurement of the switch with the fix off and on (`--nocapture` prints the readings).
#[semio_framework_async_macros::async_test]
async fn ws42_measure_the_slab_then_forest_switch() {
    for keep in [true, false] {
        for (label, held) in session(keep, 8.0, 0.5).await { eprintln!("[WS42] retained={keep} {label}: {held:.1} MiB"); }
    }
}
