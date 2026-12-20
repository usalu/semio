//! ⏱️ Placement preview latency: hovering an armed capability over the demo workpiece with every shipped extension catalog installed does bounded, constant work per pointer move, and publishes its pointer transient as one single-unit ephemeral write.

use super::protocol;
use semio_s_artifact_process_process3d_harness as context;

use context::{unseeded_app_with_registry, Process3dApp};
use semio_framework::{kernel::Effect, DslValue};
use semio_plugin::artifact_app_laws::{admit_document_archive_load, decode_fixture_scene_with_lanes, dispatch_fixture_action, fixture_identity, fixture_renew_turn, meta, OriginalFixtureCaller};
use semio_plugin::{ActionMeta, MountedOwnerPolicyV1, PluginApp, ViewModel, World3dScene};
use semio_s_artifact_process_process3d_editor::*;
use semio_s_artifact_process_process3d_kit::PROCESS3D_EXAMPLE_DEMO;
use semio_s_artifact_process_process3d_modes::windows::workpiece::placement;
use std::time::{Duration, Instant};

const MOVES: usize = 24;
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
const HOVER_UNIT_CEILING: f64 = 230.0;
const HOVER_TURN_CEILING: f64 = 24.0;
const HOVER_WORK_CEILING: f64 = 24_000.0;
const HOVER_IDLE_UNIT_CEILING: u64 = 4;
const HOVER_WORKER_UNIT_CEILING: u64 = 10;

/// 📊️ What one framework command cost: wall time per phase and the counted work of the typed-operation pipeline, which does not depend on the machine.
struct Command {
    times: [Duration; 3],
    turns: usize,
    work_units: u128,
    census: semio_plugin::app::TypedOperationUnitCensus,
    lanes: Vec<semio_plugin::app::TypedOperationResultLane>,
}

static LEDGER: std::sync::Mutex<Vec<Command>> = std::sync::Mutex::new(Vec::new());
const BODIES: [&str; 5] = ["process.play.main", "process.play.artifact", "process.play.catalogue", "process.play.workshop", "process.play.inspection"];

//#region 🔖️Setup
fn load_demo(app: &mut Process3dApp) {
    semio_plugin::artifact_app_laws::set_maintenance_registry_oracle(true);
    let result = context::action(app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_DEMO }))));
    let (pack, spr) = result.requested_effects.into_iter().find_map(|effect| match effect { Effect::LoadOperationDocument { pack, spr, .. } => Some((pack, spr)), _ => None }).expect("demo typed load effect");
    let operation = 91_u64;
    let fuel = OriginalFixtureCaller::turn_fuel();
    let grant = app.1.cx().retained_grant();
    admit_document_archive_load(&mut app.0, operation, protocol::DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
    for _ in 0..1_000_000 {
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renewal");
        let polled = ::semio_framework_async::poll::resolve_ready(PluginApp::poll_document_archive_load(&mut app.0, operation, &mut fixture_identity(), app.1.cx())).expect("archive status");
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            PluginApp::acknowledge_document_archive_load(&mut app.0, operation).expect("ack");
            assert_eq!(polled.state, protocol::DocumentArchiveLoadState::Ready);
            return;
        }
        let _ = PluginApp::maintenance_step(&mut app.0, app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("maintenance");
    }
    panic!("demo archive never settled");
}

fn act(app: &mut Process3dApp, view: &ViewModel, verb: &str, values: serde_json::Value) -> semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt {
    let args = semio_framework_pack_json::from_json_str::<DslValue>(&values.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("action arguments");
    let metadata = ActionMeta { view_state: Some(std::sync::Arc::new(view.clone())), ..meta("local") };
    let (work_before, census_before) = (app.1.cx().original_work_units_spent(), semio_plugin::app::typed_operation_unit_census());
    let started = Instant::now();
    let admitted = ::semio_framework_async::poll::resolve_ready(dispatch_fixture_action(&mut app.0, verb, Some(args), &metadata, &mut fixture_identity(), app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch");
    let admitted_at = Instant::now();
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("reserved");
    let reserved_at = Instant::now();
    let (receipt, turns) = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, meta("local").instance_id, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx(), OriginalFixtureCaller::maximum_turns())).expect("settle");
    LEDGER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(Command { lanes: receipt.lanes.clone(), times: [admitted_at - started, reserved_at - admitted_at, reserved_at.elapsed()], turns, work_units: app.1.cx().original_work_units_spent().saturating_sub(work_before), census: semio_plugin::app::typed_operation_unit_census() - census_before });
    receipt
}

fn armed_demo() -> (Process3dApp, ViewModel) {
    let mut app = unseeded_app_with_registry();
    load_demo(&mut app);
    context::install_contributions(&mut app, context::demonstrator_contributions_pack());
    let install = Process3dCommand::AddWorkshopMachine(semio_s_artifact_process_process3d_commands::workshop::add_workshop_machine::AddWorkshopMachine { catalog_id: "robotic".into(), machine_id: "sixAxisMill".into() });
    context::settled_dispatch(&mut app, install);
    let mut view = context::main_window_view();
    let stock_id = app.snapshot().expect("snapshot").stock_id.clone();
    let resize = semio_s_artifact_process_process3d_commands::inspector::patch_inspector::PatchInspector { target: stock_id, field: "width".into(), number: Some(2.6), text: None };
    context::settled_dispatch(&mut app, Process3dCommand::PatchInspector(resize));
    act(&mut app, &view, "placeCapability", serde_json::json!({"machineId": "sixAxisMill", "capabilityId": "mill"}));
    view.active_utility_id = Some(placement::PLACE_CAPABILITY_UTILITY.into());
    (app, view)
}
//#endregion 🔖️Setup

//#region 🔖️Measure
#[derive(Default)]
struct Spent(Vec<(&'static str, Duration)>);

impl Spent {
    fn time<T>(&mut self, label: &'static str, work: impl FnOnce() -> T) -> T {
        let started = Instant::now();
        let value = work();
        let elapsed = started.elapsed();
        match self.0.iter_mut().find(|(known, _)| *known == label) {
            Some((_, total)) => *total += elapsed,
            None => self.0.push((label, elapsed)),
        }
        value
    }
}

fn dirtied(scope: &semio_framework::kernel::UiDirtyScope, body: &str) -> bool {
    use semio_framework::kernel::UiDirtyScope;
    match scope {
        UiDirtyScope::None => false,
        UiDirtyScope::Full => true,
        UiDirtyScope::Partial { window_bodies, panel_bodies, .. } => window_bodies.iter().chain(panel_bodies).any(|dirty| dirty == body),
    }
}

/// 🖱️ One hover as the host serves it: the move, then exactly the bodies its settled scope dirties.
fn hover_once(app: &mut Process3dApp, view: &ViewModel, spent: &mut Spent, index: usize) -> (World3dScene, usize, bool) {
    let x = -0.8 + 1.6 * index as f64 / MOVES as f64;
    let receipt = spent.time("move", || act(app, view, "worldPointerMove", serde_json::json!({"position": [x, 0.0, 0.1]})));
    let scopes: Vec<_> = receipt.ui_scopes.iter().chain(receipt.ui_scope.iter()).collect();
    let (mut main, mut rendered) = (None, 0);
    for body in BODIES {
        if body != BODIES[0] && !scopes.iter().any(|scope| dirtied(scope, body)) {
            continue;
        }
        let tree = spent.time(body, || context::render_with_view(app, body, view));
        rendered += 1;
        if body == BODIES[0] {
            main = Some(tree);
        }
    }
    let narrowed = scopes.iter().all(|scope| matches!(scope, semio_framework::kernel::UiDirtyScope::Partial { engagements: false, measures: false, utilities: false, tools: false, .. }));
    let scene = decode_fixture_scene_with_lanes::<World3dScene>(&main.expect("a hover always repaints the workpiece")).expect("workpiece scene");
    (scene, rendered, narrowed)
}
//#endregion 🔖️Measure

#[test]
fn placement_hover_on_the_demo_with_every_extension_catalog_is_bounded() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut app, view) = armed_demo();
    let mut spent = Spent::default();
    let (first, ..) = hover_once(&mut app, &view, &mut spent, 0);
    assert!(first.engagement_preview_json.is_some(), "the armed capability shows its ghost on the first hover");
    let cold = std::mem::take(&mut spent);
    let mut states = std::collections::BTreeSet::new();
    let (assessments, decodes) = (placement::assessments_made(), semio_s_artifact_process_process3d_kit::catalog_decodes());
    let mut rendered_bodies = 0;
    let started = Instant::now();
    for index in 1..=MOVES {
        let (scene, rendered, narrowed) = hover_once(&mut app, &view, &mut spent, index);
        assert!(narrowed, "a hover dirties the workpiece window only: no utilities, tools, engagements or measures");
        rendered_bodies += rendered;
        let ghost = scene.engagement_preview_json.expect("ghost per hover");
        states.insert(serde_json::from_str::<Vec<serde_json::Value>>(&ghost).expect("ghost json")[0]["state"].as_str().expect("state").to_owned());
    }
    let total = started.elapsed();
    let assessed = placement::assessments_made() - assessments;
    let decoded = semio_s_artifact_process_process3d_kit::catalog_decodes() - decodes;
    eprintln!("[PLACEMENT] cold={:?}", cold.0);
    eprintln!("[PLACEMENT] per_move_ms={:.2} assessments_per_move={:.2} bodies_per_move={:.2} catalog_decodes={decoded} states={states:?}", total.as_secs_f64() * 1000.0 / MOVES as f64, assessed as f64 / MOVES as f64, rendered_bodies as f64 / MOVES as f64);
    for (label, spent) in &spent.0 {
        eprintln!("[PLACEMENT] {label:<24} {:>9.3} ms/move", spent.as_secs_f64() * 1000.0 / MOVES as f64);
    }
    let mut idle = view.clone();
    idle.active_utility_id = Some("select".into());
    let idle_started = Instant::now();
    for index in 0..MOVES {
        act(&mut app, &idle, "worldPointerMove", serde_json::json!({"position": [0.01 * index as f64, 0.0, 0.1]}));
    }
    eprintln!("[PLACEMENT] idle_select_move_ms={:.2}", idle_started.elapsed().as_secs_f64() * 1000.0 / MOVES as f64);
    assert_eq!(rendered_bodies, MOVES, "a hover re-renders the workpiece window body alone");
    assert_eq!(assessed, MOVES, "a hover assesses the placement once");
    assert_eq!(decoded, 0, "a hover never decodes the extension catalogs");
    assert!(total < Duration::from_millis(250 * MOVES as u64), "a hover costs {total:?} for {MOVES} moves");
}

/// 🧮️ The counted framework work of one command, as the mean over `commands`: it names what the typed-operation pipeline does, not how fast this machine does it.
fn mean_work(commands: &[Command]) -> (f64, f64, f64) {
    let count = commands.len().max(1) as f64;
    (commands.iter().map(|row| row.census.units).sum::<u64>() as f64 / count, commands.iter().map(|row| row.turns).sum::<usize>() as f64 / count, commands.iter().map(|row| row.work_units).sum::<u128>() as f64 / count)
}

#[test]
fn hover_framework_work_is_counted_and_bounded() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut app, view) = armed_demo();
    let mut spent = Spent::default();
    hover_once(&mut app, &view, &mut spent, 0);
    LEDGER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
    for index in 1..=MOVES {
        hover_once(&mut app, &view, &mut spent, index);
    }
    let hovers = std::mem::take(&mut *LEDGER.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    let mut idle = view.clone();
    idle.active_utility_id = Some("select".into());
    for index in 0..MOVES {
        act(&mut app, &idle, "worldPointerMove", serde_json::json!({"position": [0.01 * index as f64, 0.0, 0.1]}));
    }
    let selects = std::mem::take(&mut *LEDGER.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    for (name, commands) in [("hover", &hovers), ("select", &selects)] {
        let (units, turns, work) = mean_work(commands);
        let count = commands.len().max(1) as f64;
        let phase = |index: usize| commands.iter().map(|row| row.times[index]).sum::<Duration>().as_secs_f64() * 1000.0 / count;
        eprintln!("[PLACEMENT] {name}: units={units:.1} settle_turns={turns:.1} work_units={work:.0} dispatch_ms={:.2} reserved_ms={:.3} settle_ms={:.2} last_census=[{}]", phase(0), phase(1), phase(2), commands.last().map(|row| row.census).unwrap_or_default());
    }
    for (index, command) in hovers.iter().enumerate() {
        assert!(command.lanes.is_empty(), "hover {index} queued a result page beyond its single-unit ephemeral write: {:?}", command.lanes);
        assert_eq!(command.census.ephemeral, 1, "hover {index} publishes its pointer transient as exactly one ephemeral write unit");
        assert_eq!(command.census.page, 0, "hover {index} spent a result-page unit on a pure pointer transient");
        assert!(command.census.idle <= HOVER_IDLE_UNIT_CEILING, "hover {index} spent {} idle units", command.census.idle);
        assert!(command.census.worker <= HOVER_WORKER_UNIT_CEILING, "hover {index} spent {} worker units", command.census.worker);
    }
    let (units, turns, work) = mean_work(&hovers);
    assert!(units <= HOVER_UNIT_CEILING, "a hover spends {units:.1} typed-operation units, ceiling {HOVER_UNIT_CEILING}");
    assert!(turns <= HOVER_TURN_CEILING, "a hover settles in {turns:.1} turns, ceiling {HOVER_TURN_CEILING}");
    assert!(work <= HOVER_WORK_CEILING, "a hover spends {work:.0} original work units, ceiling {HOVER_WORK_CEILING}");
    let slowest = hovers.iter().map(|row| row.times.iter().sum::<Duration>()).max().unwrap_or_default();
    assert!(slowest < Duration::from_millis(250), "the slowest hover command took {slowest:?}");
}

#[test]
fn panel_renders_reuse_the_decoded_extension_catalogs() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut app, view) = armed_demo();
    context::render_with_view(&mut app, BODIES[2], &view);
    let decodes = semio_s_artifact_process_process3d_kit::catalog_decodes();
    let mut spent = Spent::default();
    for body in [BODIES[2], BODIES[3], BODIES[2], BODIES[3]] {
        spent.time(body, || context::render_with_view(&mut app, body, &view));
    }
    eprintln!("[PLACEMENT] panels {:?}", spent.0);
    assert_eq!(semio_s_artifact_process_process3d_kit::catalog_decodes(), decodes, "repeated catalogue and workshop renders decode the pack zero times");
}
