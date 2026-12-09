use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::gumball::*;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::fem3d_gumball_tick;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::Fem3dGumballMotion;
use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::gumball::Fem3dGumballTool;
use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model as model_window;
use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results as results_window;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dPlayApp;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::retained_command::ArtifactCommandWorkStep;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::EphemeralEmit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::ViewModel;
use semio_framework_tool_machine::GesturePhase;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::fem_gumball_drive;
use semio_s_artifact_fem_2d_editor_transient::editor::fem2d::transient::FemGumballTransientMutation;
use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model;
use crate::context::close;
use crate::context::dispatch;
use crate::context::dispatch_rows;
use crate::context::fem3d_demo_app;
use crate::context::history_verb;
use crate::context::render;
use crate::context::view;
use crate::context::Fem3dApp;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_framework::kernel::HistoryEntry;
use semio_plugin::HistoryView;
fn demo() -> crate::context::Retiring<Fem3dSnapshot> {
    crate::context::Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo snapshot"))
}

fn translate(dx: f64, phase: Option<&str>) -> Fem3dCommand {
    Fem3dCommand::TranslateSelection(translate_selection::TranslateSelection { ids: vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()], dx, dy: 0.0, dz: 0.0, phase: phase.map(str::to_string), reason: None })
}

fn node_position(app: &Fem3dApp, id: &str) -> [f64; 3] {
    let snapshot = app.snapshot().expect("snapshot");
    let node = snapshot.nodes.iter().find(|node| node.id.as_str() == id).expect("node");
    [node.x, node.y, node.z]
}

fn english(row: &HistoryEntry) -> String {
    row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string()
}

/// 🧭️ The unmounted route commits a one-shot as the relative `move-selection` leaf — never a per-step amend — refreshes
/// both world windows, publishes nothing for a step that moves nothing, and refuses a streamed phase, which needs the
/// retained route's transient.
#[test]
fn the_unmounted_route_commits_one_relative_leaf_and_refuses_a_stream() {
    let doc = demo();
    let history = HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let emit = translate_selection::handle(&translate_selection::TranslateSelection { ids: vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()], dx: 0.5, dy: -0.25, dz: 0.0, phase: None, reason: None }, &view, &cfg).expect("emit");
    let [Fem3dMutation::MoveSelection(leaf)] = emit.artifact_mutations.as_slice() else { panic!("one relative leaf: {:?}", emit.artifact_mutations) };
    assert_eq!((leaf.node_ids.clone(), leaf.dx, leaf.dy), (vec!["n20_l1".to_string()], 0.5, -0.25));
    let UiDirtyScope::Partial { window_bodies, .. } = &emit.ui_scope else { panic!("partial scope") };
    assert_eq!(window_bodies, &vec![model::FEM3D_BODY_MODEL.to_string(), results_window::FEM3D_BODY_RESULTS.to_string()]);
    let idle = translate_selection::handle(&translate_selection::TranslateSelection { ids: vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()], dx: 0.0, dy: 0.0, dz: 0.0, phase: None, reason: None }, &view, &cfg).expect("emit");
    assert!(idle.artifact_mutations.is_empty(), "a zero step publishes nothing");
    let rotate = rotate_selection::handle(&rotate_selection::RotateSelection { ids: vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap(), semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n00_l1").unwrap()], ax: 0.0, ay: 0.0, az: 1.0, angle: 0.3, phase: None, reason: None }, &view, &cfg).expect("emit");
    assert!(matches!(rotate.artifact_mutations.as_slice(), [Fem3dMutation::MoveSelection(leaf)] if leaf.angle == 0.3));
    let scale = scale_selection::handle(&scale_selection::ScaleSelection { ids: vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("solid", "sol1").unwrap()], sx: 2.0, sy: 1.0, sz: 1.0, phase: None, reason: None }, &view, &cfg).expect("emit");
    assert!(matches!(scale.artifact_mutations.as_slice(), [Fem3dMutation::MoveSelection(leaf)] if leaf.solid_ids == ["sol1"] && leaf.sx == 2.0));
    assert!(translate_selection::handle(&translate_selection::TranslateSelection { ids: vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()], dx: 0.5, dy: 0.0, dz: 0.0, phase: Some("stream".into()), reason: None }, &view, &cfg).is_err());
}

/// 🕹️ LAW: an id-less payload moves the live framework selection.
#[test]
fn an_id_less_payload_moves_the_live_selection() {
    let doc = demo();
    let history = HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let live = semio_s_artifact_fem_3d_editor::editor::fem3d::fem3d_route(&Fem3dCommand::TranslateSelection(translate_selection::TranslateSelection { ids: Vec::new(), dx: 0.0, dy: 0.0, dz: 1.0, phase: None, reason: None }), &view, &cfg, || vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()], None).expect("route");
    let [Fem3dMutation::MoveSelection(leaf)] = live.artifact_mutations.as_slice() else { panic!("the live selection moved") };
    assert_eq!(leaf.node_ids, vec!["n20_l1".to_string()]);
}

/// 🛠️ LAW: one gumball drag is one edit and one history row keyed by its tool transaction, labelled from the leaf.
#[semio_framework_async_macros::async_test]
async fn one_drag_is_one_edit_one_row_and_one_transaction() {
    let mut app = fem3d_demo_app().await;
    let before = node_position(&app, "n20_l1");
    let rows = dispatch_rows(&mut app, translate(0.5, None)).await;
    assert_eq!(rows.len(), 1, "one drag, one row: {rows:?}");
    let transaction = rows[0].transaction.as_ref().expect("the row is keyed by its tool transaction");
    assert_eq!(transaction.tool, "s.fem.fem3d@1/*#editor#translateSelection");
    assert_eq!((rows[0].op_count, rows[0].mutations.len()), (1, 1));
    assert!(rows[0].mutations[0].editable, "the yielded leaf is history-editable");
    assert_eq!(english(&rows[0]), "Move 1 node by (0.5, 0, 0)");
    assert_eq!(node_position(&app, "n20_l1")[0], before[0] + 0.5);
    close(&mut app);
}

/// 🌊️ LAW: a gesture streamed over several dispatches (every tick CUMULATIVE from the grab) is ONE transaction — previewed by the model window while it is
/// open, never history — and its commit publishes the net leaf as one edit; undo restores the node exactly.
#[semio_framework_async_macros::async_test]
async fn a_streamed_gesture_is_one_transaction_with_a_preview() {
    let mut app = fem3d_demo_app().await;
    let before = node_position(&app, "n20_l1");
    let idle = render(&mut app, model::FEM3D_BODY_MODEL);
    assert!(dispatch_rows(&mut app, translate(0.25, Some("stream"))).await.is_empty(), "a stream tick is no history");
    assert!(dispatch_rows(&mut app, translate(0.75, Some("stream"))).await.is_empty());
    assert_eq!(node_position(&app, "n20_l1"), before, "the committed document never moves mid-gesture");
    let previewed = render(&mut app, model::FEM3D_BODY_MODEL);
    assert_ne!(previewed, idle, "the model window paints the open gesture's preview");
    let rows = dispatch_rows(&mut app, translate(0.75, Some("commit"))).await;
    assert_eq!(rows.len(), 1, "the commit is one row: {rows:?}");
    assert_eq!(english(&rows[0]), "Move 1 node by (0.75, 0, 0)", "the row holds the NET leaf");
    assert_eq!(node_position(&app, "n20_l1")[0], before[0] + 0.75);
    history_verb(&mut app, "undo").await;
    assert_eq!(node_position(&app, "n20_l1"), before, "undo restores the node exactly");
    close(&mut app);
}

/// 🗄️ LAW (3D twin): the model window paints every tick of a streamed gumball gesture from the instance's resident preview on the route that carries the browser's real issued grant: a render of one tick is reproducible (the sibling window reuses the cached snapshot, nothing retires in the turn), the next tick paints its own preview, and the commit and the close hand the last snapshot to the funded close.
#[semio_framework_async_macros::async_test]
async fn the_model_window_paints_a_streamed_gumball_preview_from_the_resident_cache_under_the_browsers_issued_grant() {
    let mut app = fem3d_demo_app().await;
    let _fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    let idle = render(&mut app, model::FEM3D_BODY_MODEL);
    let mut previous = idle.clone();
    for dx in [0.25, 0.75] {
        assert!(dispatch_rows(&mut app, translate(dx, Some("stream"))).await.is_empty(), "a stream tick is no history");
        let previewed = render(&mut app, model::FEM3D_BODY_MODEL);
        assert_ne!(previewed, previous, "tick {dx} paints its own preview");
        assert_eq!(render(&mut app, model::FEM3D_BODY_MODEL), previewed, "a second render of the same tick reuses the cached preview");
        previous = previewed;
    }
    let rows = dispatch_rows(&mut app, translate(0.75, Some("commit"))).await;
    assert_eq!(rows.len(), 1, "the commit is one row: {rows:?}");
    assert_ne!(render(&mut app, model::FEM3D_BODY_MODEL), idle, "the committed document paints the moved node");
    close(&mut app);
}

/// 🧯️ LAW: a host abort drops the open gesture with zero trace, and two drags are two transactions.
#[semio_framework_async_macros::async_test]
async fn an_abort_leaves_zero_trace_and_two_drags_are_two_transactions() {
    let mut app = fem3d_demo_app().await;
    let before = node_position(&app, "n20_l1");
    dispatch(&mut app, translate(0.25, Some("stream"))).await;
    let aborted = dispatch_rows(&mut app, Fem3dCommand::TranslateSelection(translate_selection::TranslateSelection { ids: vec![semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").unwrap()], dx: 0.0, dy: 0.0, dz: 0.0, phase: Some("abort".into()), reason: Some("captureLost".into()) })).await;
    assert!(aborted.is_empty(), "an abort publishes nothing");
    assert_eq!(node_position(&app, "n20_l1"), before);
    let first = dispatch_rows(&mut app, translate(0.5, None)).await;
    let second = dispatch_rows(&mut app, translate(0.5, None)).await;
    assert_ne!(first[0].transaction.as_ref().expect("first").id, second[0].transaction.as_ref().expect("second").id, "consecutive drags never share a transaction");
    assert_eq!(node_position(&app, "n20_l1")[0], before[0] + 1.0);
    close(&mut app);
}

/// 🎚️ LAW: the handle flags live on the model window's config, are refused on a results window and
/// for an unknown flag, and toggle when no explicit value is given.
#[semio_framework_async_macros::async_test]
async fn gumball_flags_are_model_window_config() {
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let model_view = view(model::FEM3D_WINDOW_MODEL);
    let emit = set_transform_gumball_flag::handle_window(&set_transform_gumball_flag::SetTransformGumballFlag { flag: "rotate".into(), pressed: None }, &cfg, &model_view).expect("toggle");
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id(), "model-left");
    let results_view = view(results_window::FEM3D_WINDOW_RESULTS);
    assert!(set_transform_gumball_flag::handle_window(&set_transform_gumball_flag::SetTransformGumballFlag { flag: "rotate".into(), pressed: None }, &cfg, &results_view).is_err());
    assert!(set_transform_gumball_flag::handle_window(&set_transform_gumball_flag::SetTransformGumballFlag { flag: "mirror".into(), pressed: None }, &cfg, &model_view).is_err());
    assert!(set_transform_gumball_flag::handle_window(&set_transform_gumball_flag::SetTransformGumballFlag { flag: "rotate".into(), pressed: None }, &cfg, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).is_err());
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::SetTransformGumballFlag(set_transform_gumball_flag::SetTransformGumballFlag { flag: "rotate".into(), pressed: Some(false) })).await;
    close(&mut app);
}

/// 🛠️ LAW — the World3d CUMULATIVE live-consumer API end to end (`🌐️World3dHost/🧪️tests/🧫️fixtures/🛠️gumball-cumulative-protocol.json`,
/// the vector the TS host algebra is validated against): every verb dispatch the host owes for a scripted gesture, decoded
/// from its wire args exactly as the host sends them (the targets swapped for one fem3d node), publishes exactly the
/// fixture's guest edits and moves the node by its offset — and so does the same gesture with any single stream dispatch
/// dropped (a tick refused as stale is never retried) and with every stream dispatch dropped (the commit alone carries
/// the whole gesture). An aborted gesture leaves zero trace.
#[semio_framework_async_macros::async_test]
async fn the_world3d_cumulative_gumball_protocol_lands_as_its_guest_edits_whatever_ticks_are_dropped() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🛠️gumball-cumulative-protocol.json")).expect("the protocol fixture parses");
    let mut consumed = 0;
    for case in fixture["cases"].as_array().expect("cases").iter().filter(|case| case.get("guest").is_some()) {
        let name = case["name"].as_str().expect("name");
        let dispatches: Vec<&serde_json::Value> = case["steps"].as_array().expect("steps").iter().map(|step| &step["dispatch"]).filter(|dispatch| !dispatch.is_null()).collect();
        let phase = |dispatch: &serde_json::Value| dispatch["args"]["phase"].as_str().unwrap_or_default().to_string();
        let streams: Vec<usize> = (0..dispatches.len()).filter(|index| phase(dispatches[*index]) == "stream").collect();
        let aborts = dispatches.iter().any(|dispatch| phase(dispatch) == "abort");
        let mut variants: Vec<Vec<usize>> = vec![Vec::new()];
        if !aborts {
            variants.extend(streams.iter().map(|index| vec![*index]));
            variants.push(streams.clone());
        }
        for dropped in variants {
            let mut app = fem3d_demo_app().await;
            let before = node_position(&app, "n20_l1");
            let mut edits = 0;
            for (index, dispatch) in dispatches.iter().enumerate().filter(|(index, _)| !dropped.contains(index)) {
                let mut args = dispatch["args"].clone();
                args["ids"] = serde_json::json!([semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("node", "n20_l1").expect("canonical node target")]);
                let args: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(&args.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("wire args parse");
                let action = dispatch["action"].as_str().expect("action");
                let command = <EditorApp<Fem3dPlayApp> as semio_plugin::ArtifactApp>::command_from_action(action, &mut Some(args), &mut None).await.unwrap_or_else(|fault| panic!("{name}: dispatch {index} {action} decodes from the host's wire args: {}", fault.message));
                edits += dispatch_rows(&mut app, command).await.len();
            }
            let after = node_position(&app, "n20_l1");
            let offset: Vec<f64> = case["guest"]["offset"].as_array().expect("offset").iter().map(|value| value.as_f64().expect("number")).collect();
            assert_eq!(edits as u64, case["guest"]["edits"].as_u64().expect("edits"), "{name}: the published edits with stream dispatches {dropped:?} dropped");
            assert_eq!([after[0] - before[0], after[1] - before[1], after[2] - before[2]], [offset[0], offset[1], offset[2]], "{name}: the node's offset with stream dispatches {dropped:?} dropped");
            close(&mut app);
        }
        consumed += 1;
    }
    assert!(consumed >= 3, "every guest case of the cumulative protocol fixture is consumed: {consumed}");
}

/// 🌀️ LAW (F2): a ring turn of the slab `sol1` never makes it vanish or breaks the analysis. About the extrusion axis
/// (also with sensor noise on the reported axis) the slab turns and the model still builds and solves; about a tipping axis
/// the solid cannot follow, stays exactly as it was and the model still builds and solves.
#[test]
fn a_ring_turn_of_a_solid_keeps_it_and_its_analysis_alive() {
    let doc = demo();
    let sol = semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("solid", "sol1").unwrap();
    let before = doc.solids.iter().find(|s| s.id == "sol1").map(|s| (s.outline.clone(), s.base_z, s.height)).expect("sol1");
    for (axis, follows) in [([0.0, 0.0, 1.0], true), ([1e-7, -2e-7, 1.0], true), ([0.0, 0.0, -1.0], true), ([1.0, 0.0, 0.0], false), ([0.0, 1.0, 0.0], false)] {
        for angle in [0.3, 0.7853981633974483, 0.7766715171374767, 0.7941248096574199, 1.0, 1.5707963267948966, 2.356194490192345, 2.5, 3.9269908169872414, 5.497787143782138, 6.0] {
            let tick = fem3d_gumball_tick(&doc, std::slice::from_ref(&sol), Fem3dGumballMotion::Rotate { axis, angle }).expect("tick");
            let moved = crate::context::applied(&doc, &Fem3dMutation::MoveSelection(tick));
            let after = moved.solids.iter().find(|s| s.id == "sol1").map(|s| (s.outline.clone(), s.base_z, s.height)).unwrap_or_else(|| panic!("axis {axis:?} angle {angle}: the slab vanished"));
            assert!(after.0.iter().flatten().all(|value| value.is_finite()) && after.2 > 0.0, "axis {axis:?} angle {angle}: {after:?}");
            assert_eq!(after != before, follows, "axis {axis:?} angle {angle}: the slab {} follow", if follows { "must" } else { "cannot" });
            if follows {
                assert!((after.1 - before.1).abs() < 1e-6 && (after.2 - before.2).abs() < 1e-6, "axis {axis:?} angle {angle}: the extrusion is kept: {after:?}");
            }
            semio_s_artifact_fem_3d_engine::fem3d_engine::build_model(&moved, "dead").unwrap_or_else(|fault| panic!("axis {axis:?} angle {angle}: the model builds: {fault:?}"));
            semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_solve(&moved, "dead").unwrap_or_else(|fault| panic!("axis {axis:?} angle {angle}: the analysis solves: {fault:?}"));
        }
    }
}

/// 🌊️ LAW (T1 accuracy): stream ticks admitted faster than they publish (a fast pointer) never wedge the app, and a tick
/// that went stale terminates as its own refusal WITHOUT costing the gesture anything: the host sends every tick and the
/// commit cumulative from the grab, so whichever ticks survive, the commit moves the node by exactly the full gesture
/// (0.875) as one edit, and undo restores it.
#[semio_framework_async_macros::async_test]
async fn stream_ticks_in_flight_together_never_lose_the_gesture() {
    let mut app = fem3d_demo_app().await;
    let before = node_position(&app, "n20_l1");
    crate::context::dispatch_unsettled(&mut app, translate(0.25, Some("stream"))).await;
    crate::context::dispatch_unsettled(&mut app, translate(0.75, Some("stream"))).await;
    crate::context::dispatch_unsettled(&mut app, translate(0.875, Some("stream"))).await;
    let settled = crate::context::settle_pending(&mut app).await;
    assert!(settled.as_ref().err().is_none_or(|refusal| refusal.contains("interactive-job.stale")), "only the benign interactive-job.stale refusal may end an overlapping tick: {settled:?}");
    assert_eq!(node_position(&app, "n20_l1"), before, "the committed document never moves mid-gesture");
    let rows = dispatch_rows(&mut app, translate(0.875, Some("commit"))).await;
    assert_eq!(rows.len(), 1, "the commit is one row: {rows:?}");
    assert_eq!(node_position(&app, "n20_l1")[0], before[0] + 0.875, "the committed gesture moved the node by exactly the full offset");
    history_verb(&mut app, "undo").await;
    assert_eq!(node_position(&app, "n20_l1"), before, "and undo restores it exactly");
    close(&mut app);
}

/// 🔢️ Host turns one body render of a streamed gesture may cost under the browser's grant, with slack over the measured count.
const RENDER_TURNS_MAX: usize = 8;

/// 🔢️ Funded retirement steps one tick's superseded preview may cost: its snapshot is cold and retires whole in one step, with one spare.
const PREVIEW_STEPS_PER_TICK_MAX: usize = 2;

/// 🔢️ LAW (3D twin, deterministic cost, no wall clock): one pointer tick of a streamed gumball gesture, followed by both world windows, costs a small constant number of host turns on the browser's issued grant: the preview is built once per tick and shared by the windows, and its retirement is a handful of funded steps.
#[semio_framework_async_macros::async_test]
async fn a_pointer_tick_costs_a_small_constant_number_of_host_turns_under_the_browsers_issued_grant() {
    let mut app = fem3d_demo_app().await;
    let fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    let mut dispatches = Vec::new();
    for dx in [0.25, 0.5, 0.75, 1.0] {
        let mut marks = vec![(fuel.turns(), Fem3dPlayApp::parked_preview_counts())];
        assert!(dispatch_rows(&mut app, translate(dx, Some("stream"))).await.is_empty(), "a stream tick is no history");
        for body in [model::FEM3D_BODY_MODEL, results_window::FEM3D_BODY_RESULTS] {
            marks.push((fuel.turns(), Fem3dPlayApp::parked_preview_counts()));
            render(&mut app, body);
        }
        marks.push((fuel.turns(), Fem3dPlayApp::parked_preview_counts()));
        let [dispatch, model_render, results_render]: [(usize, usize, usize); 3] = std::array::from_fn(|phase| (marks[phase + 1].0 - marks[phase].0, marks[phase + 1].1.0 - marks[phase].1.0, marks[phase + 1].1.1 - marks[phase].1.1));
        assert!(model_render.0 <= RENDER_TURNS_MAX && results_render.0 <= RENDER_TURNS_MAX, "a render of either world window costs at most {RENDER_TURNS_MAX} host turns: {model_render:?} {results_render:?}");
        assert!(model_render.1 + results_render.1 + dispatch.1 <= PREVIEW_STEPS_PER_TICK_MAX, "the superseded preview retires in a handful of funded steps per tick: {dispatch:?} {model_render:?} {results_render:?}");
        assert_eq!(results_render.1, 0, "the sibling window reuses the resident preview");
        assert!(dispatch.2 + model_render.2 + results_render.2 <= PREVIEW_STEPS_PER_TICK_MAX, "no more than a handful of host maintenance turns retire a tick");
        dispatches.push(dispatch.0);
    }
    assert!(dispatches[1..].windows(2).all(|pair| pair[0] == pair[1]), "a tick dispatch costs a constant number of host turns that does not grow with the ticks of one gesture: {dispatches:?}");
    close(&mut app);
}

/// ❄️ LAW (3D twin): a FEM snapshot, preview or committed, is cold: its persistent node and material pages and every plain list quote the heap they release, within the cold release ceiling, so the funded close retires it in one step and not one per row.
#[test]
fn a_snapshot_is_cold_so_a_superseded_preview_retires_in_one_step() {
    use semio_framework_value::retirement::RetireOwned;
    let snapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo snapshot");
    let quote = snapshot.retirement_cold_bytes().expect("the demo snapshot is cold");
    assert!(quote > 0 && quote <= semio_framework_value::retirement::COLD_RELEASE_CEILING_BYTES, "its quote {quote} fits one funded release");
    <Fem3dSnapshot as semio_framework_value::FromValue>::retire_decoded(snapshot);
}
