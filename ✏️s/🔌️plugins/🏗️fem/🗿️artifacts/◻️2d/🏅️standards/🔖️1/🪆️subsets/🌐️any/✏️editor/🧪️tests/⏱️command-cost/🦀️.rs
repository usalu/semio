//! ⏱️ Per-command guest cost of the FEM 2D editor: settle turns and retained-clone copied bytes and items per command, with the largest turns by stage. See `fem-command-cost-2026-12-09.md` in the ticket.

use crate::context::{fem2d_mounted_app, view, Fem2dApp, FEM2D_TEST_INSTANCE};
use semio_plugin::artifact_app_laws as laws;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::{canvas_pointer_down, canvas_pointer_move, canvas_pointer_up, set_camera};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::{add_node, patch_node, remove_selection};
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::{fem2d_entity_target_id, FEM2D_GRANULARITY_NODE};
use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model as model_window;

/// 🔬️ What one command cost end to end: ingress, reserved drive and publication settle.
#[derive(Clone, Debug, Default)]
pub struct CommandCost {
    pub label: &'static str,
    pub turns: usize,
    pub host_turns: usize,
    pub reserved_turns: usize,
    pub copied_bytes: usize,
    pub copied_items: usize,
    pub ingress_copied_bytes: usize,
    pub peak_turn_copied_bytes: usize,
    pub wall_millis: u128,
    pub settle: Vec<laws::TypedOperationTurnCost>,
    pub ingress_units: Vec<(u64, laws::MaintenanceUnitCost)>,
    pub settle_units: Vec<(u64, laws::MaintenanceUnitCost)>,
    pub branches: Vec<(&'static str, laws::BatchBranchCost)>,
    pub phases: Vec<(&'static str, laws::PreparationPhaseCost)>,
    pub seals: Vec<(&'static str, laws::SealTraversalCost)>,
    pub canonical: (u64, u64, u32),
    pub windows: [(u64, u128); 3],
    pub scopes: Vec<String>,
}

/// 🧭️ The pipeline phase one settle turn belongs to, read from the operation stage its trace row names (needs `SEMIO_COMMAND_COST_TRACE`): admission, reducer (`Worker`), publication preparation (`Publishing`), page presentation and its acknowledgement (`AwaitingAck`), retirement (`Retiring`); a turn that names no operation is the settle sweep after it.
pub fn phase_of(turn: &laws::TypedOperationTurnCost) -> &'static str {
    let text = turn.operation.as_str();
    if text.is_empty() {
        "untraced"
    } else if text.contains("latestWins=") && !text.contains("latestWins=0") {
        "admission"
    } else if text.contains("'' Retiring") || text.contains(" Retiring ") {
        "retirement"
    } else if text.contains(" AwaitingAck ") {
        "page-ack"
    } else if text.contains(" Publishing ") {
        "publication"
    } else if text.contains(" Worker ") {
        "reducer"
    } else {
        "settle"
    }
}

/// 📊️ One phase of a command: its settle turns and what they copied and spent.
#[derive(Clone, Debug, Default)]
pub struct PhaseCost {
    pub turns: usize,
    pub items: usize,
    pub bytes: usize,
    pub micros: u128,
}

impl CommandCost {
    pub fn total_turns(&self) -> usize {
        self.turns + self.reserved_turns
    }

    /// 📊️ The settle turns grouped by [`phase_of`], in pipeline order.
    pub fn phase_costs(&self) -> Vec<(&'static str, PhaseCost)> {
        let mut phases: Vec<(&'static str, PhaseCost)> = ["admission", "reducer", "publication", "page-ack", "retirement", "settle", "untraced"].into_iter().map(|name| (name, PhaseCost::default())).collect();
        for turn in &self.settle {
            let phase = phase_of(turn);
            let slot = &mut phases.iter_mut().find(|(name, _)| *name == phase).expect("known phase").1;
            slot.turns += 1;
            slot.items += turn.copied_items;
            slot.bytes += turn.copied_bytes;
            slot.micros += turn.wall_micros;
        }
        phases.retain(|(_, cost)| cost.turns > 0);
        phases
    }

    pub fn phase_report(&self) -> String {
        self.phase_costs().iter().map(|(name, cost)| format!("{name}:{}t/{}i/{}B/{}us", cost.turns, cost.items, cost.bytes, cost.micros)).collect::<Vec<_>>().join(" ")
    }

    pub fn trace_rows(&self) -> String {
        self.settle.iter().enumerate().map(|(index, turn)| format!("  t{index:<3} {:<10} items {:>5} total {:>7} B {:>6} us publication {:>7} B/{:>5} i maintenance {:>6} B {:>6} us pub-stage {} | {}", phase_of(turn), turn.copied_items, turn.copied_bytes, turn.wall_micros, turn.publication_copied_bytes, turn.publication_copied_items, turn.maintenance_copied_bytes, turn.maintenance_wall_micros, turn.publication_stage, turn.operation)).collect::<Vec<_>>().join("
")
    }

    pub fn report(&self) -> String {
        let mut worst = self.settle.clone();
        worst.sort_by_key(|turn| std::cmp::Reverse(turn.wall_micros));
        let top = worst.iter().take(3).map(|turn| format!("{}:{}B/{}i/{}us", turn.stage, turn.copied_bytes, turn.copied_items, turn.wall_micros)).collect::<Vec<_>>().join(" ");
        let units = |units: &[(u64, laws::MaintenanceUnitCost)]| units.iter().take(3).map(|(unit, cost)| format!("u{unit}:{}x/{}B", cost.steps, cost.copied_bytes)).collect::<Vec<_>>().join(" ");
        let maintenance: usize = self.settle.iter().map(|turn| turn.maintenance_copied_bytes).sum();
        let publication: usize = self.settle.iter().map(|turn| turn.publication_copied_bytes).sum();
        let maintenance_us: u128 = self.settle.iter().map(|turn| turn.maintenance_wall_micros).sum();
        let publication_us: u128 = self.settle.iter().map(|turn| turn.publication_wall_micros).sum();
        format!("{:<28} host turns {:>4}  settle turns {:>3} (+{:>3} reserved)  copied {:>9} B {:>6} items  ingress {:>8} B  peak turn {:>8} B  wall {:>5} ms  top [{top}]
    settle: maintenance {maintenance} B {maintenance_us} us, publication {publication} B {publication_us} us; ingress units [{}]; settle units [{}]
    publication branches [{}]
    preparation phases [{}]
    seal traversals [{}] canonical bytes {} completed {} turns {} windows wide/refused/narrow {:?}", self.label, self.host_turns, self.turns, self.reserved_turns, self.copied_bytes, self.copied_items, self.ingress_copied_bytes, self.peak_turn_copied_bytes, self.wall_millis, units(&self.ingress_units), units(&self.settle_units), self.branches.iter().map(|(name, cost)| format!("{name}:{}x/{}i/{}B", cost.advances, cost.copied_items, cost.copied_bytes)).collect::<Vec<_>>().join(" "), self.phases.iter().map(|(name, cost)| format!("{name}:{}x/{}i/{}B", cost.advances, cost.copied_items, cost.copied_bytes)).collect::<Vec<_>>().join(" "), self.seals.iter().map(|(name, cost)| format!("{name}:{}x/{}i/{}B", cost.advances, cost.copied_items, cost.copied_bytes)).collect::<Vec<_>>().join(" "), self.canonical.0, self.canonical.1, self.canonical.2, self.windows)
    }
}

fn progress(app: &mut Fem2dApp) -> semio_framework_value::RetainedCloneProgress {
    app.1.cx().retained_progress()
}

fn since(app: &mut Fem2dApp, before: semio_framework_value::RetainedCloneProgress) -> (usize, usize) {
    let now = progress(app);
    (now.copied_bytes.saturating_sub(before.copied_bytes), now.copied_items.saturating_sub(before.copied_items))
}

/// 🎥️ Measures one typed command dispatched from `window_kind`: its ingress, then every settle turn.
pub async fn measure_command(app: &mut Fem2dApp, meter: &laws::HostTurnFuelGuard, label: &'static str, command: Fem2dCommand, window_kind: &str) -> CommandCost {
    let mut action = laws::meta("local");
    action.view_state = Some(view(window_kind).into());
    let start = progress(app);
    let clock = std::time::Instant::now();
    let host_turns_before = meter.turns();
    laws::take_maintenance_unit_costs();
    laws::take_batch_branch_costs();
    laws::take_preparation_phase_costs();
    laws::take_seal_traversal_costs();
    laws::take_last_seal_bytes();
    laws::take_seal_windows();
    laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let (ingress_copied_bytes, _) = since(app, start);
    let ingress_units = laws::take_maintenance_unit_costs();
    let settled = laws::settle_registered_typed_operation(&mut app.0, FEM2D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    let scopes = settled.ui_scopes.iter().map(|scope| format!("{scope:?}")).collect();
    CommandCost { label, turns: settled.turns(), host_turns: meter.turns() - host_turns_before, reserved_turns: 0, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs(), branches: laws::take_batch_branch_costs(), phases: laws::take_preparation_phase_costs(), seals: laws::take_seal_traversal_costs(), canonical: laws::take_last_seal_bytes(), windows: laws::take_seal_windows(), scopes }
}

/// 🖱️ Measures one framework `interactionSelect` pick of the given node ids: the reserved drive and its publication.
pub async fn measure_select(app: &mut Fem2dApp, meter: &laws::HostTurnFuelGuard, label: &'static str, ids: &[String]) -> CommandCost {
    let targets: Vec<semio_framework_value::DslValue> = ids.iter().map(|id| semio_framework_value::ToValue::to_value(&protocol::InteractionTarget { granularity: FEM2D_GRANULARITY_NODE.into(), id: fem2d_entity_target_id(FEM2D_GRANULARITY_NODE, id).unwrap() })).collect();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let args = semio_framework_value::DslValue::Object(vec![("domainId".into(), text("fem2d")), ("merge".into(), text("replace")), ("method".into(), text("pick")), ("targets".into(), text(&semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(targets))))]);
    let mut action = laws::meta("local");
    action.view_state = Some(view(model_window::WINDOW_KIND_ID).into());
    let start = progress(app);
    let clock = std::time::Instant::now();
    let host_turns_before = meter.turns();
    laws::take_maintenance_unit_costs();
    laws::take_batch_branch_costs();
    laws::take_preparation_phase_costs();
    laws::take_seal_traversal_costs();
    laws::take_last_seal_bytes();
    laws::take_seal_windows();
    let admitted = laws::dispatch_fixture_action(&mut app.0, "interactionSelect", Some(args), &action, &mut laws::fixture_identity(), app.1.cx(), laws::fixture_mounted_policy().maintenance).await.expect("dispatch select");
    let (ingress_copied_bytes, _) = since(app, start);
    let ingress_units = laws::take_maintenance_unit_costs();
    let (_, reserved_turns, job_steps) = laws::settle_framework_reserved_admission_counted(&mut app.0, admitted, app.1.cx()).await.expect("reserved select");
    let settled = laws::settle_registered_typed_operation(&mut app.0, FEM2D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    eprintln!("RESERVED-TURNS {label}: {reserved_turns} turns for {job_steps} job step crossings and the commit units");
    let scopes = settled.ui_scopes.iter().map(|scope| format!("{scope:?}")).collect();
    CommandCost { label, turns: settled.turns(), host_turns: meter.turns() - host_turns_before, reserved_turns, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs(), branches: laws::take_batch_branch_costs(), phases: laws::take_preparation_phase_costs(), seals: laws::take_seal_traversal_costs(), canonical: laws::take_last_seal_bytes(), windows: laws::take_seal_windows(), scopes }
}

/// 🖼️ What one body render cost: the retained copy and the wall clock a refresh pass asks of the guest per body.
#[derive(Clone, Debug)]
pub struct RenderCost {
    pub body: &'static str,
    pub copied_bytes: usize,
    pub copied_items: usize,
    pub wall_micros: u128,
}

/// 🖼️ The body keys a pick refreshes: the model window, then the inspection, results and artifact panels.
pub const PICK_REFRESH_BODIES: [&str; 4] = [model_window::BODY_KEY, "fem2d.play.inspection", "fem2d.play.results-panel", "fem2d.play.artifact"];

/// 🖼️ Renders `body` once and reports what it copied and how long it took.
pub fn measure_render(app: &mut Fem2dApp, body: &'static str) -> RenderCost {
    let start = progress(app);
    let clock = std::time::Instant::now();
    crate::context::render(app, body);
    let (copied_bytes, copied_items) = since(app, start);
    RenderCost { body, copied_bytes, copied_items, wall_micros: clock.elapsed().as_micros() }
}

/// 🖱️ One whole pick as the shell drives it: the typed press, whose `interactionSelect` effect the reactor folds inline (the host never sees a second command), then the render of every body the pick's declared scope refreshes.
pub struct PickPipeline {
    pub press: CommandCost,
    pub renders: Vec<RenderCost>,
}

impl PickPipeline {
    pub fn items(&self) -> usize {
        self.press.copied_items + self.renders.iter().map(|render| render.copied_items).sum::<usize>()
    }

    pub fn bytes(&self) -> usize {
        self.press.copied_bytes + self.renders.iter().map(|render| render.copied_bytes).sum::<usize>()
    }

    pub fn report(&self) -> String {
        let renders = self.renders.iter().map(|render| format!("{}:{}i/{}B/{}us", render.body, render.copied_items, render.copied_bytes, render.wall_micros)).collect::<Vec<_>>().join(" ");
        format!("press {}i/{}B/{}ms/{}hostturns scope {:?}\n    phases [{}]\n    renders [{renders}] total {}i/{}B", self.press.copied_items, self.press.copied_bytes, self.press.wall_millis, self.press.host_turns, self.press.scopes, self.press.phase_report(), self.items(), self.bytes())
    }
}

/// 🖱️ Measures one pick pipeline that changes the selection: first the framework pick of `elsewhere` moves the selection away, then the press over the demo node under the canvas point `(520, 387)` and a render of each body of the scope the press declared.
pub async fn measure_pick(app: &mut Fem2dApp, meter: &laws::HostTurnFuelGuard, elsewhere: &str) -> PickPipeline {
    measure_select(app, meter, "pick away", &[elsewhere.to_owned()]).await;
    let press = measure_command(app, meter, "pick press", click(false), model_window::WINDOW_KIND_ID).await;
    let renders = PICK_REFRESH_BODIES.iter().map(|body| measure_render(app, body)).collect();
    PickPipeline { press, renders }
}

/// 🧪️ The commands of one interactive session on the demo document, in the order a user issues them.
pub async fn profile_session(app: &mut Fem2dApp, meter: &laws::HostTurnFuelGuard) -> Vec<CommandCost> {
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.get().clone()).collect();
    let mut costs = Vec::new();
    costs.push(measure_command(app, &meter, "setCamera #1", Fem2dCommand::SetCamera(set_camera::SetCamera { x: 1.0, y: 2.0, zoom: 1.25 }), model_window::WINDOW_KIND_ID).await);
    costs.push(measure_command(app, &meter, "setCamera #2", Fem2dCommand::SetCamera(set_camera::SetCamera { x: 2.0, y: 2.0, zoom: 1.5 }), model_window::WINDOW_KIND_ID).await);
    costs.push(measure_select(app, &meter, "select node", &nodes[..1]).await);
    costs.push(measure_select(app, &meter, "select other node", &nodes[1..2]).await);
    costs.push(measure_command(app, &meter, "addNode", Fem2dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0 }), model_window::WINDOW_KIND_ID).await);
    let added = app.snapshot_ref().nodes.iter().last().expect("added").id.get().clone();
    costs.push(measure_command(app, &meter, "patchNode", Fem2dCommand::PatchNode(patch_node::PatchNode { id: added.clone(), field: "x".into(), value: "7".into() }), model_window::WINDOW_KIND_ID).await);
    costs.push(measure_command(app, &meter, "removeSelection (1 node)", Fem2dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem2d_entity_target_id(FEM2D_GRANULARITY_NODE, &added).unwrap()] }), model_window::WINDOW_KIND_ID).await);
    costs
}

/// 🔬️ Prints the per-command cost table; run with `--nocapture`.
#[semio_framework_async_macros::async_test]
async fn command_cost_profile_2d() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    for cost in profile_session(&mut app, &meter).await {
        eprintln!("COMMAND-COST {}", cost.report());
        if std::env::var_os("SEMIO_COMMAND_COST_TRACE").is_some() && (cost.label == "setCamera #2" || cost.label == "addNode") {
            eprintln!("COMMAND-TRACE {}
{}", cost.label, cost.trace_rows());
        }
    }
}

/// ⛽️ Fuel one host turn grants in the browser; the native fixture grants 2,000,000.
pub const HOST_TURN_FUEL: u64 = 50_000_000;

/// 🎒️ The ceilings one command may cost under the interactive host grant (64 items, 1 MiB copy per turn): `(turns, items, bytes)`.
pub struct CostCeiling {
    pub turns: usize,
    pub host_turns: usize,
    pub items: usize,
    pub bytes: usize,
}

/// 🎥️ A camera commit writes one window config record: bounded, whatever the document holds.
pub const SET_CAMERA_CEILING: CostCeiling = CostCeiling { turns: 20, host_turns: 95, items: 1_245, bytes: 1_060_000 };
/// 🖱️ A pick moves one selection record: no document copy, no window config publication.
pub const SELECTION_CEILING: CostCeiling = CostCeiling { turns: 25, host_turns: 113, items: 395, bytes: 181_300 };
/// ✏️ A document edit costs its delta: one node added, patched or removed.
pub const DOCUMENT_EDIT_CEILING: CostCeiling = CostCeiling { turns: 9, host_turns: 49, items: 585, bytes: 775_400 };

fn within(cost: &CommandCost, ceiling: &CostCeiling) {
    eprintln!("COMMAND-COST {}", cost.report());
    assert!(cost.total_turns() <= ceiling.turns, "{} took {} turns, ceiling {}: {}", cost.label, cost.total_turns(), ceiling.turns, cost.report());
    assert!(cost.host_turns <= ceiling.host_turns, "{} took {} host turns, ceiling {}: {}", cost.label, cost.host_turns, ceiling.host_turns, cost.report());
    assert!(cost.copied_items <= ceiling.items, "{} copied {} items, ceiling {}: {}", cost.label, cost.copied_items, ceiling.items, cost.report());
    assert!(cost.copied_bytes <= ceiling.bytes, "{} copied {} bytes, ceiling {}: {}", cost.label, cost.copied_bytes, ceiling.bytes, cost.report());
    for turn in &cost.settle {
        assert!(turn.publication_copied_bytes == 0 || !turn.stage.starts_with("maintenance."), "{} publication turn labelled as maintenance stage {}", cost.label, turn.stage);
    }
}

/// 🌱️ Grows the document by `nodes` nodes through the real door, so the same command can be priced on a larger model.
async fn grow(app: &mut Fem2dApp, nodes: usize) {
    for index in 0..nodes {
        crate::context::dispatch(app, Fem2dCommand::AddNode(add_node::AddNode { x: index as f64, y: 1.0 })).await;
    }
}

/// ⚖️ Whether `grown` costs no more than a tenth over `base` plus a fixed slack: the command pays for its delta, not for the document.
fn independent_of_the_document(base: &CommandCost, grown: &CommandCost) {
    let bound = |small: usize| small + small / 10 + 16;
    assert!(grown.copied_items <= bound(base.copied_items), "{} items grew with the document: {} -> {}", base.label, base.copied_items, grown.copied_items);
    assert!(grown.copied_bytes <= bound(base.copied_bytes) + 4096, "{} bytes grew with the document: {} -> {}", base.label, base.copied_bytes, grown.copied_bytes);
    assert!(grown.host_turns <= bound(base.host_turns), "{} host turns grew with the document: {} -> {}", base.label, base.host_turns, grown.host_turns);
    assert!(grown.total_turns() <= bound(base.total_turns()), "{} turns grew with the document: {} -> {}", base.label, base.total_turns(), grown.total_turns());
}

fn camera(zoom: f64) -> Fem2dCommand {
    Fem2dCommand::SetCamera(set_camera::SetCamera { x: 1.0, y: 2.0, zoom })
}

/// ⚖️ LAW: a camera commit stays inside its ceiling and costs the same on a larger document.
#[semio_framework_async_macros::async_test]
async fn a_camera_commit_costs_a_bounded_window_config_write_independent_of_the_document() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    measure_command(&mut app, &meter, "setCamera warm", camera(1.1), model_window::WINDOW_KIND_ID).await;
    let base = measure_command(&mut app, &meter, "setCamera", camera(1.2), model_window::WINDOW_KIND_ID).await;
    within(&base, &SET_CAMERA_CEILING);
    grow(&mut app, 30).await;
    let grown = measure_command(&mut app, &meter, "setCamera (30 nodes more)", camera(1.3), model_window::WINDOW_KIND_ID).await;
    within(&grown, &SET_CAMERA_CEILING);
    independent_of_the_document(&base, &grown);
}

/// ⚖️ LAW: a pick stays inside its ceiling and costs the same on a larger document.
#[semio_framework_async_macros::async_test]
async fn a_selection_pick_copies_no_document_and_costs_the_same_on_a_larger_document() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.get().clone()).collect();
    measure_select(&mut app, &meter, "select warm", &nodes[..1]).await;
    let base = measure_select(&mut app, &meter, "select", &nodes[1..2]).await;
    within(&base, &SELECTION_CEILING);
    grow(&mut app, 30).await;
    measure_select(&mut app, &meter, "select warm (30 nodes more)", &nodes[2..3]).await;
    let grown = measure_select(&mut app, &meter, "select (30 nodes more)", &nodes[..1]).await;
    within(&grown, &SELECTION_CEILING);
    independent_of_the_document(&base, &grown);
}

/// 🖱️ A plain pick press and its release on the demo node under the canvas point `(520, 387)` of an 800x600 viewport.
fn click(release: bool) -> Fem2dCommand {
    if release {
        Fem2dCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { x: 520.0, y: 387.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, alt: false, cancelled: false, path: Vec::new() })
    } else {
        Fem2dCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { x: 520.0, y: 387.0, width: 800.0, height: 600.0, button: 0, shift: false, ctrl: false, meta: false, alt: false })
    }
}

/// 🖱️ A pick press: the typed command plus the framework `interactionSelect` it requests, one bounded interaction.
pub const POINTER_DOWN_CEILING: CostCeiling = CostCeiling { turns: 21, host_turns: 99, items: 1_020, bytes: 570_400 };
/// 🪶️ A release that tracks no gesture: no effect, no mutation and no refresh scope, so it pays only the floor every typed command pays (ingress, one result page and its acknowledgement, retirement) and never more than the press.
pub const POINTER_UP_NOOP_CEILING: CostCeiling = CostCeiling { turns: 21, host_turns: 99, items: 871, bytes: 554_400 };

/// ⚖️ LAW: a plain click costs two bounded commands and the release adds no work of its own: it stays inside its ceiling, never costs more than the press, and the whole click stays inside the sum of the two ceilings. The guest handler of the release is pinned to a no-op (no effect, no refresh scope) by `a_plain_pick_press_and_its_untracked_release_ask_for_no_refresh_of_their_own`.
#[semio_framework_async_macros::async_test]
async fn a_plain_click_costs_two_bounded_commands_and_its_release_does_no_work_of_its_own() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    measure_command(&mut app, &meter, "pointerDown warm", click(false), model_window::WINDOW_KIND_ID).await;
    measure_command(&mut app, &meter, "pointerUp warm", click(true), model_window::WINDOW_KIND_ID).await;
    let down = measure_command(&mut app, &meter, "pointerDown (pick)", click(false), model_window::WINDOW_KIND_ID).await;
    within(&down, &POINTER_DOWN_CEILING);
    let up = measure_command(&mut app, &meter, "pointerUp (no gesture)", click(true), model_window::WINDOW_KIND_ID).await;
    if std::env::var_os("SEMIO_COMMAND_COST_TRACE").is_some() {
        eprintln!("COMMAND-TRACE {}\n{}", up.label, up.trace_rows());
    }
    within(&up, &POINTER_UP_NOOP_CEILING);
    assert!(up.copied_items <= down.copied_items && up.copied_bytes <= down.copied_bytes, "the no-op release must never cost more than the press: {} vs {} items, {} vs {} B", up.copied_items, down.copied_items, up.copied_bytes, down.copied_bytes);
    assert!(down.copied_items + up.copied_items <= POINTER_DOWN_CEILING.items + POINTER_UP_NOOP_CEILING.items, "a click costs the two ceilings at most");
}

/// 📊️ The pipeline phases of a pick press that changes the selection, measured +15 percent: `(phase, turns, items)`; the retirement and settle turns share one `wind-down` phase because the maintenance ladder moves retiring work between the two turns while their sum stays fixed.
pub const PICK_PHASE_CEILINGS: [(&str, usize, usize); 5] = [("admission", 2, 30), ("reducer", 12, 327), ("publication", 2, 81), ("page-ack", 3, 153), ("wind-down", 4, 140)];

/// ⚖️ LAW: a pick refreshes exactly the bodies that read a selection (the two canvases, the Inspection and the Artifact tree; never Results or History), stays inside its ceiling and phase ceilings, and a selection move costs one command because the reactor folds the `interactionSelect` inline.
#[semio_framework_async_macros::async_test]
async fn a_pick_refreshes_only_the_bodies_that_read_a_selection_and_spends_each_phase_inside_its_ceiling() {
    std::env::set_var("SEMIO_COMMAND_COST_TRACE", "1");
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.get().clone()).collect();
    measure_pick(&mut app, &meter, &nodes[1]).await;
    let pick = measure_pick(&mut app, &meter, &nodes[1]).await;
    eprintln!("PICK-PIPELINE {}", pick.report());
    within(&pick.press, &POINTER_DOWN_CEILING);
    let scope = pick.press.scopes.join(" ");
    for body in ["fem2d.play.model", "fem2d.play.results", "fem2d.play.inspection", "fem2d.play.artifact"] {
        assert!(scope.contains(body), "a pick must refresh {body}: {scope}");
    }
    for body in ["fem2d.play.results-panel", "framework.body.history"] {
        assert!(!scope.contains(body), "a pick must not refresh {body}, which reads no selection: {scope}");
    }
    assert!(scope.contains("measures: true") && !scope.contains("Full"), "{scope}");
    let mut phases: Vec<(&str, usize, usize)> = Vec::new();
    for (phase, cost) in pick.press.phase_costs() {
        let phase = if phase == "retirement" || phase == "settle" { "wind-down" } else { phase };
        match phases.iter_mut().find(|(name, _, _)| *name == phase) {
            Some(entry) => { entry.1 += cost.turns; entry.2 += cost.items; }
            None => phases.push((phase, cost.turns, cost.items)),
        }
    }
    for (phase, turns_taken, items_taken) in phases {
        let (_, turns, items) = PICK_PHASE_CEILINGS.iter().find(|(name, _, _)| *name == phase).unwrap_or_else(|| panic!("unexpected phase {phase}: {}", pick.press.phase_report()));
        assert!(turns_taken <= *turns && items_taken <= *items, "phase {phase} took {turns_taken} turns and {items_taken} items, ceilings {turns} and {items}: {}", pick.press.phase_report());
    }
}

/// ⚖️ LAW: adding, patching and removing one entity each cost their delta and the same on a larger document.
#[semio_framework_async_macros::async_test]
async fn a_single_entity_edit_costs_its_delta_and_not_the_document() {
    async fn session(app: &mut Fem2dApp, meter: &laws::HostTurnFuelGuard) -> Vec<CommandCost> {
        let added = measure_command(app, &meter, "addNode", Fem2dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0 }), model_window::WINDOW_KIND_ID).await;
        let id = app.snapshot_ref().nodes.iter().last().expect("added").id.get().clone();
        let patched = measure_command(app, &meter, "patchNode", Fem2dCommand::PatchNode(patch_node::PatchNode { id: id.clone(), field: "x".into(), value: "7".into() }), model_window::WINDOW_KIND_ID).await;
        let removed = measure_command(app, &meter, "removeSelection (1 node)", Fem2dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem2d_entity_target_id(FEM2D_GRANULARITY_NODE, &id).unwrap()] }), model_window::WINDOW_KIND_ID).await;
        vec![added, patched, removed]
    }
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    session(&mut app, &meter).await;
    let base = session(&mut app, &meter).await;
    grow(&mut app, 30).await;
    let grown = session(&mut app, &meter).await;
    for (small, large) in base.iter().zip(&grown) {
        within(small, &DOCUMENT_EDIT_CEILING);
        within(large, &DOCUMENT_EDIT_CEILING);
        independent_of_the_document(small, large);
    }
}

/// ⚖️ LAW: a framework interaction verb dispatched under an identity without a caller loan (the shard host's forwarded identity) is answered by its own dispatch turn, authoring through the loan of that turn: no spawned job, no reserved commit turn, the leftover interaction view as the reply, and a bounded turn count however the verb is spelled.
#[semio_framework_async_macros::async_test]
async fn an_interaction_verb_answers_in_its_dispatch_turn_without_a_job() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.get().clone()).collect();
    let pick = measure_select(&mut app, &meter, "select node", &nodes[..1]).await;
    assert_eq!(pick.reserved_turns, 0, "a pick must not run a reserved job: {}", pick.report());
    let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let mut bare = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1usize << 24, &mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("bare identity admission");
    for (verb, args) in [("selectAll", Some(semio_framework_value::DslValue::Object(vec![("domainId".into(), semio_framework_value::DslValue::String("fem2d".into()))]))), ("clearSelection", None)] {
        let mut action = laws::meta("local");
        action.view_state = Some(view(model_window::WINDOW_KIND_ID).into());
        let before = meter.turns();
        let answered = laws::dispatch_fixture_action(&mut app.0, verb, args, &action, &mut bare, app.1.cx(), laws::fixture_mounted_policy().maintenance).await.expect("dispatch interaction verb");
        assert!(answered.requested_effects.is_empty(), "{verb} must not spawn a job: {:?}", answered.requested_effects);
        assert!(answered.output.get("interactionView").is_some(), "{verb} must answer with the leftover interaction view");
        assert!(meter.turns() - before <= INTERACTION_VERB_HOST_TURNS, "{verb} took {} host turns, ceiling {INTERACTION_VERB_HOST_TURNS}", meter.turns() - before);
    }
}

/// 🖱️ Host turns one interaction verb may take from dispatch to its answer.
pub const INTERACTION_VERB_HOST_TURNS: usize = 12;

/// 🪜️ The advances (host turns inside the action dispatch) the admission of one action may take on an app that already served a command: route capture, typing and the dispatch itself.
pub const ACTION_ADMISSION_ADVANCES: usize = 9;
/// 🪜️ The advances of those that wait on the host-event route capture.
pub const ACTION_ROUTE_CAPTURE_ADVANCES: usize = 2;

/// ⚖️ LAW: every action after the first admits its source in a few funded advances: the host-event route capture (a ladder of one-unit paid steps, once per fresh view) and the typing-before ladder chain inside the turns their grant funds, and the parser the action leaves behind is retired in its own turn, so the admission count stays flat from the second command on instead of costing about fifty advances per command.
#[semio_framework_async_macros::async_test]
async fn a_command_after_the_first_admits_its_action_source_in_a_few_funded_advances() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.get().clone()).collect();
    measure_select(&mut app, &meter, "select warm", &nodes[..1]).await;
    let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let mut bare = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1usize << 24, &mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("bare identity admission");
    for round in 0..3 {
        let mut action = laws::meta("local");
        action.view_state = Some(view(model_window::WINDOW_KIND_ID).into());
        laws::take_action_turn_gates();
        let before = meter.turns();
        laws::dispatch_fixture_action(&mut app.0, "selectAll", Some(semio_framework_value::DslValue::Object(vec![("domainId".into(), semio_framework_value::DslValue::String("fem2d".into()))])), &action, &mut bare, app.1.cx(), laws::fixture_mounted_policy().maintenance).await.expect("dispatch selectAll");
        let gates = laws::take_action_turn_gates();
        let capture = gates.iter().filter(|gate| gate.starts_with("host-route")).count();
        eprintln!("ACTION-ADMISSION round {round}: {} advances, {capture} on the route capture, {} host turns, gates {gates:?}", gates.len(), meter.turns() - before);
        assert!(gates.len() <= ACTION_ADMISSION_ADVANCES, "round {round}: selectAll admitted in {} advances, ceiling {ACTION_ADMISSION_ADVANCES}: {gates:?}", gates.len());
        assert!(capture <= ACTION_ROUTE_CAPTURE_ADVANCES, "round {round}: {capture} advances waited on the host-event route capture, ceiling {ACTION_ROUTE_CAPTURE_ADVANCES}: {gates:?}");
    }
}

/// ⚖️ LAW: a one-shot edit is dispatched and published under an identity that holds no caller loan, exactly what the shard host hands the guest (its forwarded identity has an allocation port but no Work lender): the direct emission authors through its own admitted receipt and the loan of the turn, never through the identity it was handed.
#[semio_framework_async_macros::async_test]
async fn a_one_shot_edit_publishes_under_a_continuation_identity_without_a_caller_loan() {
    let mut app = fem2d_mounted_app();
    let _meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes_before = app.snapshot_ref().nodes.len();
    let mut action = laws::meta("local");
    action.view_state = Some(view(model_window::WINDOW_KIND_ID).into());
    let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let mut bare = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1usize << 24, &mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("bare identity admission");
    laws::dispatch_original_fixture_command(&mut app.0, &Fem2dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0 }), &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut bare, app.1.cx()).await.expect("dispatch under an identity without a caller loan");
    laws::settle_registered_typed_operation(&mut app.0, FEM2D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut bare, app.1.cx()).await.expect("settle under an identity without a caller loan");
    assert_eq!(app.snapshot_ref().nodes.len(), nodes_before + 1, "the one-shot addNode must land through the bare continuation identity");
}

/// ⚖️ LAW: the delete keybinding dispatches `removeSelection` with no ids, and the one-shot route resolves it against the live framework selection exactly as the worker route does: the picked node leaves the document instead of the command being refused as `fem2d.remove-selection.empty`.
#[semio_framework_async_macros::async_test]
async fn a_one_shot_remove_selection_without_ids_removes_the_live_selection() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.get().clone()).collect();
    measure_select(&mut app, &meter, "select node", &nodes[..1]).await;
    let nodes_before = app.snapshot_ref().nodes.len();
    measure_command(&mut app, &meter, "removeSelection (keybinding)", Fem2dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: Vec::new() }), model_window::WINDOW_KIND_ID).await;
    assert_eq!(app.snapshot_ref().nodes.len(), nodes_before - 1, "the idless one-shot removeSelection must remove the selected node");
}

/// ⚖️ LAW: a one-shot command the app refuses (an unknown reference) carries its refusal to the caller exactly as the worker route did: the refusal is reported, the document stays, and the refused command files no history row (its operation holds a terminal fault, so neither the command log nor the edit-row recorder claims it). The referenced-entity removal is pinned by `remove_selection_mounted_publication_is_atomic_for_selected_and_unselected_referrers`.
#[semio_framework_async_macros::async_test]
async fn a_refused_one_shot_reports_its_refusal_and_files_no_command_row() {
    let mut app = fem2d_mounted_app();
    let _meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let rows_before = app.0.render_ctx().test_history().await.commands.len();
    let supports_before = app.snapshot_ref().supports.len();
    let refusal = crate::context::dispatch_refused(&mut app, Fem2dCommand::AddSupport(semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_support::AddSupport { node_id: "ghost-node".into(), fixed: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::ALL.to_vec(), spring_tx: None, spring_ty: None, spring_rz: None })).await;
    assert!(refusal.contains("node-unknown"), "an unknown node is refused by name: {refusal}");
    assert_eq!(app.snapshot_ref().supports.len(), supports_before, "a refused addSupport leaves the document");
    assert_eq!(app.0.render_ctx().test_history().await.commands.len(), rows_before, "a refused addSupport files no command row");
    let (start, end, material, section) = {
        let snapshot = app.snapshot_ref();
        (snapshot.nodes[0].id.get().clone(), snapshot.nodes[1].id.get().clone(), snapshot.materials[0].id.get().clone(), snapshot.sections[0].id.clone())
    };
    crate::context::dispatch(&mut app, Fem2dCommand::AddBar(semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_bar::AddBar { start, end, material_id: material.clone(), section_id: section })).await;
    let rows_before = app.0.render_ctx().test_history().await.commands.len();
    let elements_before = app.snapshot_ref().elements.len();
    let refusal = crate::context::dispatch_refused(&mut app, Fem2dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem2d_entity_target_id(semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::FEM2D_GRANULARITY_MATERIAL, &material).unwrap()] })).await;
    assert!(refusal.contains("fem2d.remove-selection.material-referenced"), "a referenced material is refused by name: {refusal}");
    assert!(refusal.contains("referrers"), "the refusal keeps its params, which the declared notice names its referrers from: {refusal}");
    assert_eq!(app.snapshot_ref().elements.len(), elements_before, "a refused removal leaves the document");
    assert_eq!(app.0.render_ctx().test_history().await.commands.len(), rows_before, "a refused removal files no command row");
}

/// 🖱️ The pick pipeline as the shell drives it, printed per phase; run with `--nocapture`.
#[semio_framework_async_macros::async_test]
async fn pick_pipeline_profile_2d() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.get().clone()).collect();
    measure_pick(&mut app, &meter, &nodes[1]).await;
    let pick = measure_pick(&mut app, &meter, &nodes[1]).await;
    eprintln!("PICK-PIPELINE {}", pick.report());
    if std::env::var_os("SEMIO_COMMAND_COST_TRACE").is_some() {
        eprintln!("COMMAND-TRACE press\n{}", pick.press.trace_rows());
    }
}

/// ⚖️ LAW: a hover over the canvas costs one bounded command and asks for no refresh of its own, so the shell repaints no window or panel for a pointer move (the applied `interactionHover` declares the narrow scope it earns).
#[semio_framework_async_macros::async_test]
async fn a_hover_move_costs_a_bounded_command_and_requests_no_full_refresh() {
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let hover = || Fem2dCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { x: 520.0, y: 387.0, width: 800.0, height: 600.0, samples: vec![[500.0, 380.0], [520.0, 387.0]] });
    measure_command(&mut app, &meter, "hover warm", hover(), model_window::WINDOW_KIND_ID).await;
    let moved = measure_command(&mut app, &meter, "hover", hover(), model_window::WINDOW_KIND_ID).await;
    eprintln!("COMMAND-COST {}", moved.report());
    assert!(moved.scopes.iter().all(|scope| !scope.starts_with("Full")), "a hover must not ask for a full refresh: {:?}", moved.scopes);
    within(&moved, &POINTER_UP_NOOP_CEILING);
}

/// 🎞️ One playback step as the results panel's `forward` transport sends it: a `phaseStep` field of the tagged results window.
pub fn step_command(delta: f64) -> Fem2dCommand {
    Fem2dCommand::SetResultAnimation(semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::SetResultAnimation { phase: None, playing: None, speed: None, loop_mode: None, waveform: None, field: Some("phaseStep".into()), value: Some(delta.to_string()), window_id: Some("results-left".into()) })
}

/// 🎞️ The playback step pipeline, printed per phase; run with `--nocapture` and `SEMIO_COMMAND_COST_TRACE=1`.
#[semio_framework_async_macros::async_test]
async fn playback_step_profile_2d() {
    let kind = semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results::WINDOW_KIND_ID;
    let mut app = fem2d_mounted_app();
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    measure_command(&mut app, &meter, "step warm", step_command(0.1), kind).await;
    let step = measure_command(&mut app, &meter, "step", step_command(0.1), kind).await;
    eprintln!("COMMAND-COST {}", step.report());
    eprintln!("COMMAND-PHASES {}", step.phase_report());
    if std::env::var_os("SEMIO_COMMAND_COST_TRACE").is_some() {
        eprintln!("COMMAND-TRACE step\n{}", step.trace_rows());
    }
}
