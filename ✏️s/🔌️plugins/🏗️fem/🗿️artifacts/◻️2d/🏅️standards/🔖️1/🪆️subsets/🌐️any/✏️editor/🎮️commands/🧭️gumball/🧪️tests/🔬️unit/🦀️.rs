use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::translate_selection::handle;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::translate_selection::TranslateSelection;
use crate::context::close;
use crate::context::dispatch;
use crate::context::dispatch_rows;
use crate::context::fem2d_mounted_app;
use crate::context::history_verb;
use crate::context::render;
use crate::context::Fem2dApp;
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_framework::kernel::HistoryEntry;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::HistoryView;
use semio_plugin::NoConfig;

use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring;

fn demo() -> Fem2dSnapshotRetiring {
    Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("the bundled demo fixture parses"))
}

fn translate(dx: f64, phase: Option<&str>) -> Fem2dCommand {
    Fem2dCommand::TranslateSelection(TranslateSelection { ids: vec!["scope:1:4:node2:n1".into()], dx, dy: 0.0, dz: 0.0, phase: phase.map(str::to_string), reason: None })
}

fn x_of(app: &Fem2dApp, id: &str) -> f64 {
    app.snapshot_ref().nodes.iter().find(|node| node.id.as_str() == id).expect("node").x
}

fn english(row: &HistoryEntry) -> String {
    row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string()
}

/// 🧭️ The unmounted route commits a one-shot as the relative `move-selection` leaf — never a per-tick amend — and
/// refuses a streamed phase, which needs the retained route's transient.
#[test]
fn the_unmounted_route_commits_one_relative_leaf_and_refuses_a_stream() {
    let doc = demo();
    let history = HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let cfg = ConfigView { snapshot: &NoConfig::default(), window: None };
    let emit = handle(&TranslateSelection { ids: vec!["scope:1:4:node2:n1".into()], dx: 0.5, dy: -0.25, dz: 0.0, phase: None, reason: None }, &view, &cfg).expect("emit");
    let [Fem2dMutation::MoveSelection(leaf)] = emit.artifact_mutations.as_slice() else { panic!("one relative leaf: {:?}", emit.artifact_mutations) };
    assert_eq!((leaf.node_ids.clone(), leaf.dx, leaf.dy), (vec!["n1".to_string()], 0.5, -0.25));
    assert!(handle(&TranslateSelection { ids: vec!["scope:1:4:node2:n1".into()], dx: 0.5, dy: 0.0, dz: 0.0, phase: Some("stream".into()), reason: None }, &view, &cfg).is_err());
    let Err(refused) = handle(&TranslateSelection { ids: Vec::new(), dx: 0.5, dy: 0.0, dz: 0.0, phase: None, reason: None }, &view, &cfg) else { panic!("a transform that names no node moves nothing and says so") };
    assert_eq!(refused.code.0, "fem.gumball.empty-selection");
}

/// 🛠️ LAW: one gumball drag is one edit and one history row keyed by its tool transaction, labelled from the leaf.
#[semio_framework_async_macros::async_test]
async fn one_drag_is_one_edit_one_row_and_one_transaction() {
    let mut app = fem2d_mounted_app();
    let before = x_of(&app, "n1");
    let rows = dispatch_rows(&mut app, translate(0.5, None)).await;
    assert_eq!(rows.len(), 1, "one drag, one row: {rows:?}");
    let transaction = rows[0].transaction.as_ref().expect("the row is keyed by its tool transaction");
    assert_eq!(transaction.tool, "s.fem.fem2d@1/*#editor#translateSelection");
    assert_eq!((rows[0].op_count, rows[0].mutations.len()), (1, 1));
    assert!(rows[0].mutations[0].editable, "the yielded leaf is history-editable");
    assert_eq!(english(&rows[0]), "Move 1 node by (0.5, 0)");
    assert_eq!(x_of(&app, "n1"), before + 0.5);
    close(&mut app);
}

/// 🌊️ LAW: a gesture streamed over several dispatches (every tick CUMULATIVE from the press) is ONE transaction —
/// previewed by both canvas windows while it is open, never history — and its commit publishes the net leaf as one edit;
/// undo restores the node exactly.
#[semio_framework_async_macros::async_test]
async fn a_streamed_gesture_is_one_transaction_with_a_preview() {
    let mut app = fem2d_mounted_app();
    let before = x_of(&app, "n1");
    let idle = render(&mut app, semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model::BODY_KEY);
    assert!(dispatch_rows(&mut app, translate(0.25, Some("stream"))).await.is_empty(), "a stream tick is no history");
    assert!(dispatch_rows(&mut app, translate(0.75, Some("stream"))).await.is_empty());
    assert_eq!(x_of(&app, "n1"), before, "the committed document never moves mid-gesture");
    let previewed = render(&mut app, semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model::BODY_KEY);
    assert_ne!(previewed, idle, "the model window paints the open gesture's preview");
    let rows = dispatch_rows(&mut app, translate(0.75, Some("commit"))).await;
    assert_eq!(rows.len(), 1, "the commit is one row: {rows:?}");
    assert_eq!(english(&rows[0]), "Move 1 node by (0.75, 0)", "the row holds the NET leaf");
    assert_eq!(x_of(&app, "n1"), before + 0.75);
    history_verb(&mut app, "undo").await;
    assert_eq!(x_of(&app, "n1"), before, "undo restores the node exactly");
    close(&mut app);
}

/// 🧯️ LAW: a host abort drops the open gesture with zero trace, and two drags are two transactions.
#[semio_framework_async_macros::async_test]
async fn an_abort_leaves_zero_trace_and_two_drags_are_two_transactions() {
    let mut app = fem2d_mounted_app();
    let before = x_of(&app, "n1");
    dispatch(&mut app, translate(0.25, Some("stream"))).await;
    let aborted = dispatch_rows(&mut app, Fem2dCommand::TranslateSelection(TranslateSelection { ids: vec!["scope:1:4:node2:n1".into()], dx: 0.0, dy: 0.0, dz: 0.0, phase: Some("abort".into()), reason: Some("blur".into()) })).await;
    assert!(aborted.is_empty(), "an abort publishes nothing");
    assert_eq!(x_of(&app, "n1"), before);
    let first = dispatch_rows(&mut app, translate(0.5, None)).await;
    let second = dispatch_rows(&mut app, translate(0.5, None)).await;
    assert_ne!(first[0].transaction.as_ref().expect("first").id, second[0].transaction.as_ref().expect("second").id, "consecutive drags never share a transaction");
    assert_eq!(x_of(&app, "n1"), before + 1.0);
    close(&mut app);
}

fn window_view(kind: &str) -> semio_plugin::ViewModel {
    semio_plugin::ViewModel { window_id: Some("model-left".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "model-left".into(), window_kind_id: kind.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// 🎚️ LAW: the handle flags live on the model window's config, are refused on a results window and
/// for an unknown flag, and toggle when no explicit value is given. The window config is what the model
/// body and the options rail read, so a toggle changes the drawing as well as the pressed state.
#[semio_framework_async_macros::async_test]
async fn gumball_flags_are_model_window_config() {
    use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::set_transform_gumball_flag::handle_window;
    use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::set_transform_gumball_flag::SetTransformGumballFlag;
    use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model;
    use semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results;
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let toggle = |flag: &str| SetTransformGumballFlag { flag: flag.into(), pressed: None };
    let emit = handle_window(&toggle("rotate"), &cfg, &window_view(model::WINDOW_KIND_ID)).expect("toggle");
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id(), "model-left");
    assert!(handle_window(&toggle("rotate"), &cfg, &window_view(results::WINDOW_KIND_ID)).is_err());
    assert!(handle_window(&toggle("mirror"), &cfg, &window_view(model::WINDOW_KIND_ID)).is_err());
    assert!(handle_window(&toggle("rotate"), &cfg, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).is_err());
    let mut app = fem2d_mounted_app();
    dispatch(&mut app, Fem2dCommand::SetTransformGumballFlag(SetTransformGumballFlag { flag: "rotate".into(), pressed: Some(false) })).await;
    close(&mut app);
}

/// 🌊️ LAW (T1 accuracy): stream ticks admitted faster than they publish (a fast pointer) never wedge the app, and a tick
/// that went stale terminates as its own refusal WITHOUT costing the gesture anything: the host sends every tick and the
/// commit cumulative from the press, so whichever ticks survive, the commit moves the node by exactly the full gesture
/// (0.875) as one edit, and undo restores it.
#[semio_framework_async_macros::async_test]
async fn stream_ticks_in_flight_together_never_lose_the_gesture() {
    let mut app = fem2d_mounted_app();
    let before = x_of(&app, "n1");
    crate::context::dispatch_unsettled(&mut app, translate(0.25, Some("stream"))).await;
    crate::context::dispatch_unsettled(&mut app, translate(0.75, Some("stream"))).await;
    crate::context::dispatch_unsettled(&mut app, translate(0.875, Some("stream"))).await;
    let settled = crate::context::settle_pending(&mut app).await;
    assert!(settled.as_ref().err().is_none_or(|refusal| refusal.contains("interactive-job.stale")), "only the benign interactive-job.stale refusal may end an overlapping tick: {settled:?}");
    assert_eq!(x_of(&app, "n1"), before, "the committed document never moves mid-gesture");
    let rows = dispatch_rows(&mut app, translate(0.875, Some("commit"))).await;
    assert_eq!(rows.len(), 1, "the commit is one row: {rows:?}");
    assert_eq!(x_of(&app, "n1"), before + 0.875, "the committed gesture moved the node by exactly the full offset");
    history_verb(&mut app, "undo").await;
    assert_eq!(x_of(&app, "n1"), before, "and undo restores it exactly");
    close(&mut app);
}

fn node_target(id: &str) -> String {
    semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::fem2d_entity_target_id(semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::FEM2D_GRANULARITY_NODE, id).expect("node identity")
}

fn panel_projection(app: &mut Fem2dApp) -> String {
    use semio_s_artifact_fem_2d_editor_panels::editor::fem2d::panels::artifact::{BODY_KEY, TREE_NAMESPACE};
    let opened = ["materials", "sections"].into_iter().map(|suffix| semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: format!("{TREE_NAMESPACE}.{suffix}"), open: Some(true), offset: 0, rows: 8 }).collect();
    let view = semio_plugin::ViewModel { tree_windows: opened, tree_viewport_rows: Some(512), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, BODY_KEY, &view, app.1.cx())).expect("the artifact tree window refreshes without a receipt fault")
}

/// 🌳️ LAW: a streamed gumball translate or axis scale commits exactly one history row, and the artifact tree window still refreshes after it, after the next gesture and after its undo; a refresh never faults on a semantic receipt that differs from its original receiving grant, so the instance keeps its history.
#[semio_framework_async_macros::async_test]
async fn a_streamed_translate_or_axis_scale_keeps_the_artifact_tree_window_refreshable() {
    let mut app = fem2d_mounted_app();
    streamed_translate_and_axis_scale_refresh_roundtrip(&mut app).await;
    close(&mut app);
}

/// 🌐️ LAW: the same streamed translate and axis scale commit followed by tree window refreshes terminates, one history row per gesture, on the route that carries the browser's real issued grant (the interactive component's per-turn grant, the browser shard's turn fuel, the host lifetime), where a quote above that grant faults on its semantic receipt.
#[semio_framework_async_macros::async_test]
async fn a_streamed_translate_or_axis_scale_refreshes_the_tree_under_the_browsers_issued_grant() {
    let mut app = fem2d_mounted_app();
    let _fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    streamed_translate_and_axis_scale_refresh_roundtrip(&mut app).await;
    close(&mut app);
}

/// 🌐️ LAW: the browser's whole gumball session (translate, undo one step, axis scale, uniform scale, each followed by a tree window refresh) keeps every committed row and never faults on a receipt that differs from its receiving grant, on the route that carries the browser's real issued grant.
#[semio_framework_async_macros::async_test]
async fn a_browser_gumball_session_translate_undo_axis_scale_and_uniform_scale_keeps_its_history() {
    let mut app = fem2d_mounted_app();
    let _fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    let app = &mut app;
    let ridge = node_target("ridge");
    let pair = vec![node_target("n1"), node_target("ridge")];
    let before = x_of(&*app, "ridge");
    panel_projection(app);
    let translate = |dx: f64, phase: &str| Fem2dCommand::TranslateSelection(TranslateSelection { ids: vec![ridge.clone()], dx, dy: 0.0, dz: 0.0, phase: Some(phase.into()), reason: None });
    let scale = |sx: f64, sy: f64, phase: &str| Fem2dCommand::ScaleSelection(semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::scale_selection::ScaleSelection { ids: pair.clone(), sx, sy, sz: 1.0, phase: Some(phase.into()), reason: None });
    for (dx, phase) in [(0.25, "stream"), (0.5, "commit")] {
        let rows = dispatch_rows(app, translate(dx, phase)).await;
        assert_eq!(rows.len(), usize::from(phase == "commit"), "translate {phase}: {rows:?}");
        panel_projection(app);
    }
    history_verb(app, "undo").await;
    panel_projection(app);
    assert_eq!(x_of(&*app, "ridge"), before, "the translate undoes");
    for (sx, sy, phase) in [(1.2, 1.0, "stream"), (1.4, 1.0, "commit"), (1.1, 1.1, "stream"), (1.3, 1.3, "commit")] {
        let rows = dispatch_rows(app, scale(sx, sy, phase)).await;
        assert_eq!(rows.len(), usize::from(phase == "commit"), "scale {sx}x{sy} {phase}: {rows:?}");
        panel_projection(app);
    }
    history_verb(app, "undo").await;
    history_verb(app, "undo").await;
    panel_projection(app);
    close(app);
}

/// 🌐️ LAW: with no gesture open, the model window and the artifact tree render and release their tree under the browser's real issued grant, so a refused render after a gesture is the gesture's and not the idle tree's.
#[semio_framework_async_macros::async_test]
async fn the_idle_windows_render_under_the_browsers_issued_grant() {
    let mut app = fem2d_mounted_app();
    let _fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    render(&mut app, semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model::BODY_KEY);
    panel_projection(&mut app);
    close(&mut app);
}

/// 🗄️ LAW: the model window paints every tick of a streamed gumball gesture from the instance's resident preview on the route that carries the browser's real issued grant: a render of one tick is reproducible (the sibling window reuses the cached snapshot, nothing retires in the turn), the next tick paints its own preview, and the commit and the close hand the last snapshot to the funded close.
#[semio_framework_async_macros::async_test]
async fn the_model_window_paints_a_streamed_gumball_preview_from_the_resident_cache_under_the_browsers_issued_grant() {
    use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model::BODY_KEY;
    let mut app = fem2d_mounted_app();
    let _fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    let idle = render(&mut app, BODY_KEY);
    let mut previous = idle.clone();
    for dx in [0.25, 0.75] {
        assert!(dispatch_rows(&mut app, translate(dx, Some("stream"))).await.is_empty(), "a stream tick is no history");
        let previewed = render(&mut app, BODY_KEY);
        assert_ne!(previewed, previous, "tick {dx} paints its own preview");
        assert_eq!(render(&mut app, BODY_KEY), previewed, "a second render of the same tick reuses the cached preview");
        previous = previewed;
    }
    let rows = dispatch_rows(&mut app, translate(0.75, Some("commit"))).await;
    assert_eq!(rows.len(), 1, "the commit is one row: {rows:?}");
    assert_ne!(render(&mut app, BODY_KEY), idle, "the committed document paints the moved node");
    close(&mut app);
}

async fn streamed_translate_and_axis_scale_refresh_roundtrip(app: &mut Fem2dApp) {
    let idle = panel_projection(app);
    let ridge = node_target("ridge");
    let pair = vec![node_target("n1"), node_target("ridge")];
    let before = x_of(&*app, "ridge");
    let translate = |dx: f64, phase: &str| Fem2dCommand::TranslateSelection(TranslateSelection { ids: vec![ridge.clone()], dx, dy: 0.0, dz: 0.0, phase: Some(phase.into()), reason: None });
    for (dx, phase) in [(0.25, "stream"), (0.75, "stream")] {
        assert!(dispatch_rows(app, translate(dx, phase)).await.is_empty(), "a stream tick is no history");
        panel_projection(app);
    }
    let rows = dispatch_rows(app, translate(0.75, "commit")).await;
    assert_eq!(rows.len(), 1, "the translate commit is one history row: {rows:?}");
    assert_ne!(panel_projection(app), idle, "the tree shows the moved node");
    assert_eq!(x_of(&*app, "ridge"), before + 0.75);
    let scale = |sx: f64, phase: &str| Fem2dCommand::ScaleSelection(semio_s_artifact_fem_2d_editor::editor::fem2d::commands::gumball::scale_selection::ScaleSelection { ids: pair.clone(), sx, sy: 1.0, sz: 1.0, phase: Some(phase.into()), reason: None });
    for (sx, phase) in [(1.1, "stream"), (1.4, "stream")] {
        assert!(dispatch_rows(app, scale(sx, phase)).await.is_empty(), "a stream tick is no history");
        panel_projection(app);
    }
    let rows = dispatch_rows(app, scale(1.4, "commit")).await;
    assert_eq!(rows.len(), 1, "the axis scale commit is one history row: {rows:?}");
    panel_projection(app);
    history_verb(app, "undo").await;
    history_verb(app, "undo").await;
    panel_projection(app);
    assert_eq!(x_of(&*app, "ridge"), before, "both gestures undo exactly");
}

/// 🔢️ Host turns one body render of a streamed gesture may cost under the browser's grant, the measured four with slack.
const RENDER_TURNS_MAX: usize = 8;

/// 🔢️ Funded retirement steps one tick's superseded preview may cost: its snapshot is cold and retires whole in one step, with one spare.
const PREVIEW_STEPS_PER_TICK_MAX: usize = 2;

/// 🔢️ Host turns one stream tick's dispatch and settlement may cost, the measured 164 with slack.
const DISPATCH_TURNS_MAX: usize = 200;

/// 🔢️ LAW (deterministic cost, no wall clock): one pointer tick of a streamed gumball gesture, followed by every body the browser renders after it (both canvas windows and the artifact panel), costs a small constant number of host turns on the browser's issued grant. The preview is built once per tick and shared by the canvas windows, a dock panel builds none, and its retirement is a handful of funded steps.
#[semio_framework_async_macros::async_test]
async fn a_pointer_tick_costs_a_small_constant_number_of_host_turns_under_the_browsers_issued_grant() {
    use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dPlayApp;
    use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model;
    use semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results;
    let mut app = fem2d_mounted_app();
    let fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    let mut dispatches = Vec::new();
    for dx in [0.25, 0.5, 0.75, 1.0] {
        let mut marks = vec![(fuel.turns(), Fem2dPlayApp::parked_preview_counts())];
        assert!(dispatch_rows(&mut app, translate(dx, Some("stream"))).await.is_empty(), "a stream tick is no history");
        for body in [model::BODY_KEY, results::BODY_KEY] {
            marks.push((fuel.turns(), Fem2dPlayApp::parked_preview_counts()));
            render(&mut app, body);
        }
        marks.push((fuel.turns(), Fem2dPlayApp::parked_preview_counts()));
        panel_projection(&mut app);
        marks.push((fuel.turns(), Fem2dPlayApp::parked_preview_counts()));
        let [dispatch, model_render, results_render, panel_render]: [(usize, usize, usize); 4] = std::array::from_fn(|phase| (marks[phase + 1].0 - marks[phase].0, marks[phase + 1].1.0 - marks[phase].1.0, marks[phase + 1].1.1 - marks[phase].1.1));
        assert!(model_render.0 <= RENDER_TURNS_MAX && results_render.0 <= RENDER_TURNS_MAX && panel_render.0 <= RENDER_TURNS_MAX, "a render of any body costs at most {RENDER_TURNS_MAX} host turns: {model_render:?} {results_render:?} {panel_render:?}");
        assert!(model_render.1 + results_render.1 + panel_render.1 + dispatch.1 <= PREVIEW_STEPS_PER_TICK_MAX, "the superseded preview retires in a handful of funded steps per tick: {dispatch:?} {model_render:?} {results_render:?} {panel_render:?}");
        assert_eq!((results_render.1, panel_render.1), (0, 0), "the sibling window reuses the resident preview and a dock panel builds none");
        assert!(dispatch.2 + model_render.2 + results_render.2 + panel_render.2 <= PREVIEW_STEPS_PER_TICK_MAX, "no more than a handful of host maintenance turns retire a tick");
        dispatches.push(dispatch.0);
    }
    assert!(dispatches[0] <= 2 * DISPATCH_TURNS_MAX && dispatches[1..].iter().all(|turns| *turns <= DISPATCH_TURNS_MAX), "a tick dispatch costs a constant number of host turns: {dispatches:?}");
    assert!(dispatches[1..].windows(2).all(|pair| pair[0] == pair[1]), "and the cost does not grow with the ticks of one gesture: {dispatches:?}");
    close(&mut app);
}

/// ❄️ LAW: a FEM snapshot, preview or committed, is cold: its persistent node and material pages and every plain list quote the heap they release, within the cold release ceiling, so the funded close retires it in one step and not one per row.
#[test]
fn a_snapshot_is_cold_so_a_superseded_preview_retires_in_one_step() {
    use semio_framework_value::retirement::RetireOwned;
    let snapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("the bundled demo fixture parses");
    let quote = snapshot.retirement_cold_bytes().expect("the demo snapshot is cold");
    assert!(quote > 0 && quote <= semio_framework_value::retirement::COLD_RELEASE_CEILING_BYTES, "its quote {quote} fits one funded release");
    <semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot as semio_framework_value::FromValue>::retire_decoded(snapshot);
}
