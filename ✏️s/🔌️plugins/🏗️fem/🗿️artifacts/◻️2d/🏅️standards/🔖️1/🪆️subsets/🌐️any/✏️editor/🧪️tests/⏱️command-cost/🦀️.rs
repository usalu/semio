//! ⏱️ Per-command guest cost of the FEM 2D editor: settle turns and retained-clone copied bytes and items per command, with the largest turns by stage. See `fem-command-cost-2026-12-09.md` in the ticket.

use crate::context::{fem2d_mounted_app, view, Fem2dApp, FEM2D_TEST_INSTANCE};
use semio_plugin::artifact_app_laws as laws;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_camera;
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::{add_node, patch_node, remove_selection};
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::{fem2d_entity_target_id, FEM2D_GRANULARITY_NODE};
use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model as model_window;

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

fn progress(app: &mut Fem2dApp) -> semio_framework_value::RetainedCloneProgress {
    app.1.cx().retained_progress()
}

fn since(app: &mut Fem2dApp, before: semio_framework_value::RetainedCloneProgress) -> (usize, usize) {
    let now = progress(app);
    (now.copied_bytes.saturating_sub(before.copied_bytes), now.copied_items.saturating_sub(before.copied_items))
}

/// 🎥️ Measures one typed command dispatched from `window_kind`: its ingress, then every settle turn.
pub async fn measure_command(app: &mut Fem2dApp, label: &'static str, command: Fem2dCommand, window_kind: &str) -> CommandCost {
    let mut action = laws::meta("local");
    action.view_state = Some(view(window_kind).into());
    let start = progress(app);
    let clock = std::time::Instant::now();
    laws::take_maintenance_unit_costs();
    laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let (ingress_copied_bytes, _) = since(app, start);
    let ingress_units = laws::take_maintenance_unit_costs();
    let settled = laws::settle_registered_typed_operation(&mut app.0, FEM2D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    CommandCost { label, turns: settled.turns(), reserved_turns: 0, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs() }
}

/// 🖱️ Measures one framework `interactionSelect` pick of the given node ids: the reserved drive and its publication.
pub async fn measure_select(app: &mut Fem2dApp, label: &'static str, ids: &[String]) -> CommandCost {
    let targets: Vec<semio_framework_value::DslValue> = ids.iter().map(|id| semio_framework_value::ToValue::to_value(&protocol::InteractionTarget { granularity: FEM2D_GRANULARITY_NODE.into(), id: fem2d_entity_target_id(FEM2D_GRANULARITY_NODE, id).unwrap() })).collect();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let args = semio_framework_value::DslValue::Object(vec![("domainId".into(), text("fem2d")), ("merge".into(), text("replace")), ("method".into(), text("pick")), ("targets".into(), text(&semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(targets))))]);
    let mut action = laws::meta("local");
    action.view_state = Some(view(model_window::WINDOW_KIND_ID).into());
    let start = progress(app);
    let clock = std::time::Instant::now();
    laws::take_maintenance_unit_costs();
    let admitted = laws::dispatch_fixture_action(&mut app.0, "interactionSelect", Some(args), &action, &mut laws::fixture_identity(), app.1.cx(), laws::fixture_mounted_policy().maintenance).await.expect("dispatch select");
    let (ingress_copied_bytes, _) = since(app, start);
    let ingress_units = laws::take_maintenance_unit_costs();
    let (_, reserved_turns) = laws::settle_framework_reserved_admission_counted(&mut app.0, admitted, app.1.cx()).await.expect("reserved select");
    let settled = laws::settle_registered_typed_operation(&mut app.0, FEM2D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    CommandCost { label, turns: settled.turns(), reserved_turns, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs() }
}

/// 🧪️ The commands of one interactive session on the demo document, in the order a user issues them.
pub async fn profile_session(app: &mut Fem2dApp) -> Vec<CommandCost> {
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().map(|node| node.id.clone()).collect();
    let mut costs = Vec::new();
    costs.push(measure_command(app, "setCamera #1", Fem2dCommand::SetCamera(set_camera::SetCamera { x: 1.0, y: 2.0, zoom: 1.25 }), model_window::WINDOW_KIND_ID).await);
    costs.push(measure_command(app, "setCamera #2", Fem2dCommand::SetCamera(set_camera::SetCamera { x: 2.0, y: 2.0, zoom: 1.5 }), model_window::WINDOW_KIND_ID).await);
    costs.push(measure_select(app, "select node", &nodes[..1]).await);
    costs.push(measure_select(app, "select other node", &nodes[1..2]).await);
    costs.push(measure_command(app, "addNode", Fem2dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0 }), model_window::WINDOW_KIND_ID).await);
    let added = app.snapshot_ref().nodes.last().expect("added").id.clone();
    costs.push(measure_command(app, "patchNode", Fem2dCommand::PatchNode(patch_node::PatchNode { id: added.clone(), field: "x".into(), value: "7".into() }), model_window::WINDOW_KIND_ID).await);
    costs.push(measure_command(app, "removeSelection (1 node)", Fem2dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem2d_entity_target_id(FEM2D_GRANULARITY_NODE, &added).unwrap()] }), model_window::WINDOW_KIND_ID).await);
    costs
}

/// 🔬️ Prints the per-command cost table; run with `--nocapture`.
#[semio_framework_async_macros::async_test]
async fn command_cost_profile_2d() {
    let mut app = fem2d_mounted_app();
    for cost in profile_session(&mut app).await {
        eprintln!("COMMAND-COST {}", cost.report());
    }
}
