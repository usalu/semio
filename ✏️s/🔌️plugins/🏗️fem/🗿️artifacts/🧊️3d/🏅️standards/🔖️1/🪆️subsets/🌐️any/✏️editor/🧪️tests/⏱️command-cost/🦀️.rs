//! ⏱️ Per-command guest cost of the FEM 3D editor: settle turns and retained-clone copied bytes and items per command, with the largest turns by stage. See `fem-command-cost-2026-12-09.md` in the ticket.

use crate::context::{self, fem3d_demo_app, view, Fem3dApp};
use semio_plugin::artifact_app_laws as laws;
use semio_plugin::PluginApp;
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
}

impl CommandCost {
    pub fn total_turns(&self) -> usize {
        self.turns + self.reserved_turns
    }

    pub fn trace_rows(&self) -> String {
        self.settle.iter().enumerate().map(|(index, turn)| format!("  t{index:<3} total {:>7} B publication {:>7} B/{:>5} i maintenance {:>6} B pub-stage {} | {}", turn.copied_bytes, turn.publication_copied_bytes, turn.publication_copied_items, turn.maintenance_copied_bytes, turn.publication_stage, turn.operation)).collect::<Vec<_>>().join("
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

fn progress(app: &mut Fem3dApp) -> semio_framework_value::RetainedCloneProgress {
    app.1.cx().retained_progress()
}

fn since(app: &mut Fem3dApp, before: semio_framework_value::RetainedCloneProgress) -> (usize, usize) {
    let now = progress(app);
    (now.copied_bytes.saturating_sub(before.copied_bytes), now.copied_items.saturating_sub(before.copied_items))
}

/// 🎥️ Measures one typed command dispatched from `window_kind`: its ingress, then every settle turn.
pub async fn measure_command(app: &mut Fem3dApp, meter: &laws::HostTurnFuelGuard, label: &'static str, command: Fem3dCommand, window_kind: &str) -> CommandCost {
    let mut action = laws::meta(&app.3);
    action.view_state = Some(std::sync::Arc::new(view(window_kind)));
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
    let settled = laws::settle_registered_typed_operation(&mut app.0, context::FEM3D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    CommandCost { label, turns: settled.turns(), host_turns: meter.turns() - host_turns_before, reserved_turns: 0, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs(), branches: laws::take_batch_branch_costs(), phases: laws::take_preparation_phase_costs(), seals: laws::take_seal_traversal_costs(), canonical: laws::take_last_seal_bytes(), windows: laws::take_seal_windows() }
}

/// 🖱️ Measures one framework `interactionSelect` pick of the given node ids: the reserved drive and its publication.
pub async fn measure_select(app: &mut Fem3dApp, meter: &laws::HostTurnFuelGuard, label: &'static str, ids: &[String]) -> CommandCost {
    let targets: Vec<semio_framework_value::DslValue> = ids.iter().map(|id| semio_framework_value::ToValue::to_value(&protocol::InteractionTarget { granularity: FEM3D_GRANULARITY_NODE.into(), id: fem3d_entity_target(FEM3D_GRANULARITY_NODE, id).unwrap() })).collect();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    let args = semio_framework_value::DslValue::Object(vec![("domainId".into(), text("fem3d")), ("merge".into(), text("replace")), ("method".into(), text("pick")), ("targets".into(), text(&semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(targets))))]);
    let mut action = laws::meta(&app.3);
    action.view_state = Some(std::sync::Arc::new(view(FEM3D_WINDOW_MODEL)));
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
    let settled = laws::settle_registered_typed_operation(&mut app.0, context::FEM3D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("settle");
    let (copied_bytes, copied_items) = since(app, start);
    eprintln!("RESERVED-TURNS {label}: {reserved_turns} turns for {job_steps} job step crossings and the commit units");
    CommandCost { label, turns: settled.turns(), host_turns: meter.turns() - host_turns_before, reserved_turns, copied_bytes, copied_items, ingress_copied_bytes, peak_turn_copied_bytes: settled.peak_turn_copied_bytes(), wall_millis: clock.elapsed().as_millis(), settle: settled.turn_costs, ingress_units, settle_units: laws::take_maintenance_unit_costs(), branches: laws::take_batch_branch_costs(), phases: laws::take_preparation_phase_costs(), seals: laws::take_seal_traversal_costs(), canonical: laws::take_last_seal_bytes(), windows: laws::take_seal_windows() }
}

fn camera(zoom: f64) -> Fem3dCommand {
    Fem3dCommand::SetCamera(semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_camera::SetCamera { camera: semio_os_kernel::Viewport3dOrbit { position: [8.0, -3.0, 5.0], target: [0.0; 3], zoom, up: None } })
}

/// 🧪️ The commands of one interactive session on the demo document, in the order a user issues them.
pub async fn profile_session(app: &mut Fem3dApp, meter: &laws::HostTurnFuelGuard) -> Vec<CommandCost> {
    let nodes: Vec<String> = app.snapshot().expect("snapshot").nodes.iter().map(|node| node.id.get().clone()).collect();
    let mut costs = Vec::new();
    costs.push(measure_command(app, &meter, "setCamera #1", camera(1.25), FEM3D_WINDOW_MODEL).await);
    costs.push(measure_command(app, &meter, "setCamera #2", camera(1.5), FEM3D_WINDOW_MODEL).await);
    costs.push(measure_select(app, &meter, "select node", &nodes[..1]).await);
    costs.push(measure_select(app, &meter, "select other node", &nodes[1..2]).await);
    costs.push(measure_command(app, &meter, "addNode", Fem3dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0, z: 9.0 }), FEM3D_WINDOW_MODEL).await);
    let added = app.snapshot().expect("snapshot").nodes.iter().last().expect("added").id.get().clone();
    costs.push(measure_command(app, &meter, "patchNode", Fem3dCommand::PatchNode(patch_node::PatchNode { id: added.clone(), field: "x".into(), value: "7".into() }), FEM3D_WINDOW_MODEL).await);
    costs.push(measure_command(app, &meter, "removeSelection (1 node)", Fem3dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem3d_entity_target(FEM3D_GRANULARITY_NODE, &added).unwrap()] }), FEM3D_WINDOW_MODEL).await);
    let _ = FEM3D_WINDOW_RESULTS;
    costs
}

/// 🔬️ Prints the per-command cost table; run with `--nocapture`.
#[semio_framework_async_macros::async_test]
async fn command_cost_profile_3d() {
    let mut app = fem3d_demo_app().await;
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    for cost in profile_session(&mut app, &meter).await {
        eprintln!("COMMAND-COST {}", cost.report());
        if std::env::var_os("SEMIO_COMMAND_COST_TRACE").is_some() && (cost.label == "setCamera #2" || cost.label == "addNode" || cost.label == "select other node") {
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
pub const SET_CAMERA_CEILING: CostCeiling = CostCeiling { turns: 20, host_turns: 95, items: 1_250, bytes: 1_086_000 };
/// 🖱️ A pick moves one selection record: no document copy, no window config publication.
pub const SELECTION_CEILING: CostCeiling = CostCeiling { turns: 25, host_turns: 112, items: 380, bytes: 176_500 };
/// ✏️ A document edit costs its delta: one node added, patched or removed.
pub const DOCUMENT_EDIT_CEILING: CostCeiling = CostCeiling { turns: 9, host_turns: 49, items: 585, bytes: 775_700 };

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
async fn grow(app: &mut Fem3dApp, nodes: usize) {
    for index in 0..nodes {
        context::dispatch(app, Fem3dCommand::AddNode(add_node::AddNode { x: index as f64, y: 1.0, z: 2.0 })).await;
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

/// ⚖️ LAW: a camera commit stays inside its ceiling, never publishes into the document, and costs the same on a larger document.
#[semio_framework_async_macros::async_test]
async fn a_camera_commit_costs_a_bounded_window_config_write_independent_of_the_document() {
    let mut app = fem3d_demo_app().await;
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    measure_command(&mut app, &meter, "setCamera warm", camera(1.1), FEM3D_WINDOW_MODEL).await;
    let before = app.document_pack().await.expect("document pack");
    let base = measure_command(&mut app, &meter, "setCamera", camera(1.2), FEM3D_WINDOW_MODEL).await;
    let after = app.document_pack().await.expect("document pack");
    assert!(before.pack == after.pack && before.spr == after.spr, "a camera commit must not touch the document bytes");
    within(&base, &SET_CAMERA_CEILING);
    grow(&mut app, 30).await;
    let grown = measure_command(&mut app, &meter, "setCamera (30 nodes more)", camera(1.3), FEM3D_WINDOW_MODEL).await;
    within(&grown, &SET_CAMERA_CEILING);
    independent_of_the_document(&base, &grown);
}

/// ⚖️ LAW: a selection move refreshes exactly the bodies that read a selection (the two worlds, the Inspection and the Artifact tree; never Results or History) and a hover only the worlds, so a pick asks the guest to render four bodies instead of every panel.
#[test]
fn a_pick_refreshes_only_the_bodies_that_read_a_selection() {
    use semio_framework::kernel::UiDirtyScope;
    use semio_plugin::{ArtifactEditor, InteractionVerb};
    use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dPlayApp;
    let names = |list: &[&str]| list.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    for verb in [InteractionVerb::Select, InteractionVerb::ClearSelection, InteractionVerb::SelectAll] {
        let Some(UiDirtyScope::Partial { window_bodies, panel_bodies, .. }) = Fem3dPlayApp::interaction_scope(verb, &["fem3d"]) else { panic!("{verb:?} must declare a partial scope") };
        assert_eq!(window_bodies, names(&["fem3d.play.model", "fem3d.play.results"]), "{verb:?}");
        assert_eq!(panel_bodies, names(&["fem3d.play.inspection", "fem3d.play.artifact"]), "{verb:?}");
    }
    let Some(UiDirtyScope::Partial { panel_bodies, .. }) = Fem3dPlayApp::interaction_scope(InteractionVerb::Hover, &["fem3d"]) else { panic!("hover must declare a partial scope") };
    assert!(panel_bodies.is_empty());
}

/// ⚖️ LAW: a pick stays inside its ceiling and costs the same on a larger document.
#[semio_framework_async_macros::async_test]
async fn a_selection_pick_copies_no_document_and_costs_the_same_on_a_larger_document() {
    let mut app = fem3d_demo_app().await;
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot().expect("snapshot").nodes.iter().map(|node| node.id.get().clone()).collect();
    measure_select(&mut app, &meter, "select warm", &nodes[..1]).await;
    let base = measure_select(&mut app, &meter, "select", &nodes[1..2]).await;
    within(&base, &SELECTION_CEILING);
    grow(&mut app, 30).await;
    measure_select(&mut app, &meter, "select warm (30 nodes more)", &nodes[2..3]).await;
    let grown = measure_select(&mut app, &meter, "select (30 nodes more)", &nodes[..1]).await;
    within(&grown, &SELECTION_CEILING);
    independent_of_the_document(&base, &grown);
}

/// ⚖️ LAW: adding, patching and removing one entity each cost their delta and the same on a larger document.
#[semio_framework_async_macros::async_test]
async fn a_single_entity_edit_costs_its_delta_and_not_the_document() {
    async fn session(app: &mut Fem3dApp, meter: &laws::HostTurnFuelGuard) -> Vec<CommandCost> {
        let added = measure_command(app, &meter, "addNode", Fem3dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0, z: 9.0 }), FEM3D_WINDOW_MODEL).await;
        let id = app.snapshot().expect("snapshot").nodes.iter().last().expect("added").id.get().clone();
        let patched = measure_command(app, &meter, "patchNode", Fem3dCommand::PatchNode(patch_node::PatchNode { id: id.clone(), field: "x".into(), value: "7".into() }), FEM3D_WINDOW_MODEL).await;
        let removed = measure_command(app, &meter, "removeSelection (1 node)", Fem3dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem3d_entity_target(FEM3D_GRANULARITY_NODE, &id).unwrap()] }), FEM3D_WINDOW_MODEL).await;
        vec![added, patched, removed]
    }
    let mut app = fem3d_demo_app().await;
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
    let mut app = fem3d_demo_app().await;
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot().expect("snapshot").nodes.iter().map(|node| node.id.get().clone()).collect();
    let pick = measure_select(&mut app, &meter, "select node", &nodes[..1]).await;
    assert_eq!(pick.reserved_turns, 0, "a pick must not run a reserved job: {}", pick.report());
    let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let mut bare = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1usize << 24, &mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("bare identity admission");
    for (verb, args) in [("selectAll", Some(semio_framework_value::DslValue::Object(vec![("domainId".into(), semio_framework_value::DslValue::String("fem3d".into()))]))), ("clearSelection", None)] {
        let mut action = laws::meta(&app.3);
        action.view_state = Some(std::sync::Arc::new(view(FEM3D_WINDOW_MODEL)));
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
pub const ACTION_ADMISSION_ADVANCES: usize = 8;
/// 🪜️ The advances of those that wait on the host-event route capture.
pub const ACTION_ROUTE_CAPTURE_ADVANCES: usize = 2;

/// ⚖️ LAW: every action after the first admits its source in a few funded advances: the host-event route capture (a ladder of one-unit paid steps, once per fresh view) and the typing-before ladder chain inside the turns their grant funds, and the parser the action leaves behind is retired in its own turn, so the admission count stays flat from the second command on instead of costing about fifty advances per command.
#[semio_framework_async_macros::async_test]
async fn a_command_after_the_first_admits_its_action_source_in_a_few_funded_advances() {
    let mut app = fem3d_demo_app().await;
    let meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes: Vec<String> = app.snapshot().expect("snapshot").nodes.iter().map(|node| node.id.get().clone()).collect();
    measure_select(&mut app, &meter, "select warm", &nodes[..1]).await;
    for round in 0..3 {
        let mut action = laws::meta(&app.3);
        action.view_state = Some(std::sync::Arc::new(view(FEM3D_WINDOW_MODEL)));
        laws::take_action_turn_gates();
        let before = meter.turns();
        laws::dispatch_fixture_action(&mut app.0, "selectAll", Some(semio_framework_value::DslValue::Object(vec![("domainId".into(), semio_framework_value::DslValue::String("fem3d".into()))])), &action, &mut laws::fixture_identity(), app.1.cx(), laws::fixture_mounted_policy().maintenance).await.expect("dispatch selectAll");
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
    let mut app = fem3d_demo_app().await;
    let _meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let nodes_before = app.snapshot().expect("snapshot").nodes.len();
    let mut action = laws::meta(&app.3);
    action.view_state = Some(std::sync::Arc::new(view(FEM3D_WINDOW_MODEL)));
    let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
    let mut bare = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1usize << 24, &mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("bare identity admission");
    laws::dispatch_original_fixture_command(&mut app.0, &Fem3dCommand::AddNode(add_node::AddNode { x: 9.0, y: 9.0, z: 9.0 }), &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut bare, app.1.cx()).await.expect("dispatch under an identity without a caller loan");
    laws::settle_registered_typed_operation(&mut app.0, context::FEM3D_TEST_INSTANCE, laws::fixture_mounted_policy(), &mut bare, app.1.cx()).await.expect("settle under an identity without a caller loan");
    assert_eq!(app.snapshot().expect("snapshot").nodes.len(), nodes_before + 1, "the one-shot addNode must land through the bare continuation identity");
}

/// ⚖️ LAW: a one-shot command the app refuses (an unknown reference, a referenced entity deleted) carries its refusal to the caller exactly as the worker route did: the refusal names its code, the document stays, and the refused command files no history row (its operation holds a terminal fault, so neither the command log nor the edit-row recorder claims it).
#[semio_framework_async_macros::async_test]
async fn a_refused_one_shot_reports_its_refusal_and_files_no_command_row() {
    let mut app = fem3d_demo_app().await;
    let _meter = laws::arm_host_turn_fuel(HOST_TURN_FUEL);
    let _grant = laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let rows_before = app.0.render_ctx().test_history().await.commands.len();
    let supports_before = app.snapshot().expect("snapshot").supports.len();
    let refusal = context::dispatch_refused(&mut app, Fem3dCommand::AddSupport(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_support::AddSupport { node_id: "ghost-node".into(), fixed: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::ALL.to_vec() })).await;
    assert!(refusal.contains("fem3d.reference.node-unknown"), "an unknown node is refused by name: {refusal}");
    assert_eq!(app.snapshot().expect("snapshot").supports.len(), supports_before, "a refused addSupport leaves the document");
    assert_eq!(app.0.render_ctx().test_history().await.commands.len(), rows_before, "a refused addSupport files no command row");
    let (start, end, material, section) = {
        let snapshot = app.snapshot().expect("snapshot");
        (snapshot.nodes[0].id.get().clone(), snapshot.nodes[1].id.get().clone(), snapshot.materials[0].id.get().clone(), snapshot.sections[0].id.clone())
    };
    context::dispatch(&mut app, Fem3dCommand::AddBar(semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_bar::AddBar { start, end, material_id: material.clone(), section_id: section })).await;
    let rows_before = app.0.render_ctx().test_history().await.commands.len();
    let elements_before = app.snapshot().expect("snapshot").elements.len();
    let refusal = context::dispatch_refused(&mut app, Fem3dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec![fem3d_entity_target(semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_MATERIAL, &material).unwrap()] })).await;
    assert!(refusal.contains("fem3d.remove-selection.material-referenced"), "a referenced material is refused by name: {refusal}");
    assert!(refusal.contains("referrers"), "the refusal keeps its params, which the declared notice names its referrers from: {refusal}");
    assert_eq!(app.snapshot().expect("snapshot").elements.len(), elements_before, "a refused removal leaves the document");
    assert_eq!(app.0.render_ctx().test_history().await.commands.len(), rows_before, "a refused removal files no command row");
}
