//! ⏱️ Per-command guest cost of the FEM 3D editor: settle turns and retained-clone copied bytes and items per command, with the largest turns by stage. See `fem-command-cost-2026-12-09.md` in the ticket.

use crate::context::{self, fem3d_demo_app, view, Fem3dApp};
use semio_plugin::artifact_app_laws as laws;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::{add_node, patch_node, remove_selection};
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::{fem3d_entity_target, FEM3D_GRANULARITY_NODE};
use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model::FEM3D_WINDOW_MODEL;
use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::FEM3D_WINDOW_RESULTS;

/// 🔬️ What one command cost end to end: ingress, reserved drive and publication settle.
#[derive(Clone, Debug, Default)]
pub struct CommandCost {
    pub label: &'static str,
    pub turns: usize,
    pub reserved_turns: usize,
    pub copied_bytes: usize,
    pub copied_items: usize,
    pub ingress_copied_bytes: usize,
    pub peak_turn_copied_bytes: usize,
    pub wall_millis: u128,
    pub settle: Vec<laws::TypedOperationTurnCost>,
    pub ingress_units: Vec<(u64, laws::MaintenanceUnitCost)>,
    pub settle_units: Vec<(u64, laws::MaintenanceUnitCost)>,
}

impl CommandCost {
    pub fn total_turns(&self) -> usize {
        self.turns + self.reserved_turns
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
        format!("{:<28} turns {:>3} (+{:>3} reserved)  copied {:>9} B {:>6} items  ingress {:>8} B  peak turn {:>8} B  wall {:>5} ms  top [{top}]
    settle: maintenance {maintenance} B {maintenance_us} us, publication {publication} B {publication_us} us; ingress units [{}]; settle units [{}]", self.label, self.turns, self.reserved_turns, self.copied_bytes, self.copied_items, self.ingress_copied_bytes, self.peak_turn_copied_bytes, self.wall_millis, units(&self.ingress_units), units(&self.settle_units))
    }
}

fn progress(app: &mut Fem3dApp) -> semio_framework_value::RetainedCloneProgress {
    app.1.cx().retained_progress()
}

fn since(app: &mut Fem3dApp, before: semio_framework_value::RetainedCloneProgress) -> (usize, usize) {
    let now = progress(app);
    (now.copied_bytes.saturating_sub(before.copied_bytes), now.copied_items.saturating_sub(before.copied_items))
}

/// 🎥️ Measures one typed command dispatched from `window_kind`: its ingress, then every settle turn.
pub async fn measure_command(app: &mut Fem3dApp, label: &'static str, command: Fem3dCommand, window_kind: &str) -> CommandCost {
    let mut action = laws::meta(&app.3);
    action.view_state = Some(std::sync::Arc::new(view(window_kind)));
    let start = progress(app);
    let clock = std::time::Instant::now();
    laws::take_maintenance_unit_costs();
    laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let (ingress_copied_bytes, _) = since(app, start);
    let ingress_units = laws::take_maintenance_unit_costs();
    let settled = laws::settle_registered_typed_operation(&mut app.0, context::FEM3D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    CommandCost { label, turns: settled.turns(), reserved_turns: 0, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs() }
}

/// 🖱️ Measures one framework `interactionSelect` pick of the given node ids: the reserved drive and its publication.
pub async fn measure_select(app: &mut Fem3dApp, label: &'static str, ids: &[String]) -> CommandCost {
    let targets: Vec<semio_framework_value::DslValue> = ids.iter().map(|id| semio_framework_value::ToValue::to_value(&protocol::InteractionTarget { granularity: FEM3D_GRANULARITY_NODE.into(), id: fem3d_entity_target(FEM3D_GRANULARITY_NODE, id).unwrap() })).collect();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let args = semio_framework_value::DslValue::Object(vec![("domainId".into(), text("fem3d")), ("merge".into(), text("replace")), ("method".into(), text("pick")), ("targets".into(), text(&semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(targets))))]);
    let mut action = laws::meta(&app.3);
    action.view_state = Some(std::sync::Arc::new(view(FEM3D_WINDOW_MODEL)));
    let start = progress(app);
    let clock = std::time::Instant::now();
    laws::take_maintenance_unit_costs();
    let admitted = laws::dispatch_fixture_action(&mut app.0, "interactionSelect", Some(args), &action, &mut laws::fixture_identity(), app.1.cx(), laws::fixture_mounted_policy().maintenance).await.expect("dispatch select");
    let (ingress_copied_bytes, _) = since(app, start);
    let ingress_units = laws::take_maintenance_unit_costs();
    let (_, reserved_turns) = laws::settle_framework_reserved_admission_counted(&mut app.0, admitted, app.1.cx()).await.expect("reserved select");
    let settled = laws::settle_registered_typed_operation(&mut app.0, context::FEM3D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    CommandCost { label, turns: settled.turns(), reserved_turns, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs() }
}

fn camera(zoom: f64) -> Fem3dCommand {
    Fem3dCommand::SetCamera(semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_camera::SetCamera { camera: semio_os_kernel::Viewport3dOrbit { position: [8.0, -3.0, 5.0], target: [0.0; 3], zoom, up: None } })
}

/// 🧪️ The commands of one interactive session on the demo document, in the order a user issues them.
pub async fn profile_session(app: &mut Fem3dApp) -> Vec<CommandCost> {
    let nodes: Vec<String> = app.snapshot().expect("snapshot").nodes.iter().map(|node| node.id.get().clone()).collect();
    let mut costs = Vec::new();
    costs.push(measure_command(app, "setCamera #1", camera(1.25), FEM3D_WINDOW_MODEL).await);
    costs.push(measure_command(app, "setCamera #2", camera(1.5), FEM3D_WINDOW_MODEL).await);
    costs.push(measure_select(app, "select node", &nodes[..1]).await);
    costs.push(measure_select(app, "select other node", &nodes[1..2]).await);
    costs.push(measure_command(app, "addNode", Fem3dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0, z: 9.0 }), FEM3D_WINDOW_MODEL).await);
    let added = app.snapshot().expect("snapshot").nodes.iter().last().expect("added").id.get().clone();
    costs.push(measure_command(app, "patchNode", Fem3dCommand::PatchNode(patch_node::PatchNode { id: added.clone(), field: "x".into(), value: "7".into() }), FEM3D_WINDOW_MODEL).await);
    costs.push(measure_command(app, "removeSelection (1 node)", Fem3dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem3d_entity_target(FEM3D_GRANULARITY_NODE, &added).unwrap()] }), FEM3D_WINDOW_MODEL).await);
    let _ = FEM3D_WINDOW_RESULTS;
    costs
}

/// 🔬️ Prints the per-command cost table; run with `--nocapture`.
#[semio_framework_async_macros::async_test]
async fn command_cost_profile_3d() {
    let mut app = fem3d_demo_app().await;
    for cost in profile_session(&mut app).await {
        eprintln!("COMMAND-COST {}", cost.report());
    }
}
