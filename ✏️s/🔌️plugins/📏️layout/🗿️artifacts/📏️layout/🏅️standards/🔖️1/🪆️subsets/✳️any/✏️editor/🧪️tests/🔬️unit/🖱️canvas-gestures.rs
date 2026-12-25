//! 🖱️ Laws for whole canvas gestures of a freshly opened document, driven as the browser drives them: each event is one
//! action with its JSON arguments through the app's action endpoint, and the host answers the effects it returns.

use semio_framework::kernel::{Effect, HistoryEntry};
use semio_plugin::{artifact_app_laws, ActionKind, ActionMeta, DslValue, ViewModel};
use semio_s_artifact_layout_layout_editor::create_layout_app;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{layout_app_with_registry, test_screen_point, windowed_view, LayoutApp, INSTANCE, WINDOW};
use semio_s_artifact_layout_layout_editor::unit_tests::{layout_document_writing_tool_ids, LAYOUT_RETAINED_TOOL_IDS};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::transient::LayoutBlueprintWindowTransientOwner;
use semio_s_artifact_layout_layout_editor_commands::LAYOUT_INTERACTION_ELEMENTS;
use semio_s_artifact_layout_layout_engine::text_edit::TextEditSession;
use semio_s_artifact_layout_layout_model::Frame;
use serde_json::{json, Value};

/// 📐️ The canvas surface every event is measured in, in screen pixels.
const SURFACE: (f64, f64) = (800.0, 600.0);

fn view(tool: &str) -> ViewModel {
    let mut view = windowed_view().for_window_instance(WINDOW).expect("mounted blueprint window");
    view.active_tool_id = (!tool.is_empty()).then(|| tool.to_string());
    view
}

/// 📨️ One host dispatch id and every one its effects redispatch, each routed as the shell routes it: a declared command
/// through the command channel, anything else through the action channel. Answers the history rows that carry document operations.
pub(crate) async fn host(app: &mut LayoutApp, tool: &str, action: &str, args: Option<Value>) -> Vec<HistoryEntry> {
    let meta = ActionMeta { view_state: Some(std::sync::Arc::new(view(tool))), ..artifact_app_laws::meta("local") };
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut queue = std::collections::VecDeque::from([(action.to_string(), args.map(|args| DslValue::from(&args)))]);
    let definition = create_layout_app();
    let mut rows = Vec::new();
    while let Some((action, args)) = queue.pop_front() {
        let command = semio_framework::resolve_declared_command_address("", &definition, Some("edit"), &action);
        let reserved = command.is_some() || matches!(action.as_str(), "interactionSelect" | "clearSelection" | "interactionHover" | "undo");
        let dispatched = match &command {
            Some(address) => artifact_app_laws::dispatch_fixture_command(&mut app.0, address, args, Some("edit"), &meta, &mut artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await,
            None => artifact_app_laws::dispatch_fixture_action(&mut app.0, &action, args, &meta, &mut artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await,
        };
        let mut result = dispatched.unwrap_or_else(|fault| panic!("{action} refused: {fault:?}"));
        if reserved {
            result = artifact_app_laws::settle_framework_reserved_admission(&mut app.0, result, app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} refused: {fault:?}"));
        }
        let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app.0, INSTANCE, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} did not settle: {fault:?}"));
        let patches = result.history_patch.into_iter().chain(receipt.history_patches);
        rows.extend(patches.flat_map(|patch| patch.upserts).filter(|entry| entry.applied && !entry.op_lines.is_empty()));
        for effect in result.requested_effects.into_iter().chain(receipt.effects) {
            if let Effect::DispatchAction { action, args, .. } = effect {
                queue.push_back((action.to_string(), args));
            }
        }
    }
    rows
}

/// 🎯️ One pointer sample at a page point, as the canvas session sends it.
fn sample(world: [f64; 2], free: bool) -> Value {
    let camera = config::from_snapshot(None).camera;
    let (x, y) = test_screen_point(camera.x, camera.y, camera.zoom, SURFACE.0, SURFACE.1, world[0], world[1]);
    json!({ "x": x, "y": y, "width": SURFACE.0, "height": SURFACE.1, "worldX": world[0], "worldY": world[1], "shift": false, "alt": false, "ctrl": free, "meta": false })
}

async fn gesture(app: &mut LayoutApp, tool: &str, from: [f64; 2], to: [f64; 2]) -> Vec<HistoryEntry> {
    let mut rows = host(app, tool, "canvasPointerDown", Some(sample(from, true))).await;
    if from != to {
        rows.extend(host(app, tool, "canvasPointerMove", Some(sample(to, true))).await);
    }
    rows.extend(host(app, tool, "canvasPointerUp", Some(sample(to, true))).await);
    rows
}

fn frames(app: &LayoutApp) -> Vec<Frame> {
    app.0.snapshot().expect("projection").pages[0].frames.clone()
}

fn bounds(app: &LayoutApp, id: &str) -> [f64; 5] {
    let frames = frames(app);
    let bounds = frames.iter().find(|frame| frame.id() == id).expect("demo frame").bounds();
    [bounds.x, bounds.y, bounds.width, bounds.height, bounds.rotation]
}

async fn selected(app: &mut LayoutApp) -> Vec<String> {
    app.0.interaction_state().await.selection.get(LAYOUT_INTERACTION_ELEMENTS).map(|selection| selection.ids.clone()).unwrap_or_default()
}

fn session(app: &mut LayoutApp) -> Option<TextEditSession> {
    let transient = app.0.window_transient_snapshot(&view("")).expect("window transient")?;
    let source = transient.get::<LayoutBlueprintWindowTransientOwner>().map(|state| state.text_edit.clone())?;
    TextEditSession::read(&source)
}

#[semio_framework_async_macros::async_test]
async fn the_first_press_on_a_fresh_document_selects_the_frame() {
    let mut app = layout_app_with_registry().await;
    host(&mut app, "", "canvasPointerDown", Some(sample([30.0, 30.0], false))).await;
    assert_eq!(selected(&mut app).await, vec!["frame-1".to_string()]);
    host(&mut app, "", "canvasPointerUp", Some(sample([30.0, 30.0], false))).await;
    app.close_fixture();
}

#[semio_framework_async_macros::async_test]
async fn dragging_an_unselected_frame_moves_it_in_one_undo_step() {
    let mut app = layout_app_with_registry().await;
    let before = bounds(&app, "frame-1");
    let rows = gesture(&mut app, "", [30.0, 30.0], [90.0, 70.0]).await;
    assert_eq!(rows.len(), 1, "one gesture, one history row: {rows:?}");
    assert_eq!(bounds(&app, "frame-1"), [before[0] + 60.0, before[1] + 40.0, before[2], before[3], before[4]]);
    host(&mut app, "", "undo", None).await;
    assert_eq!(bounds(&app, "frame-1"), before);
    app.close_fixture();
}

#[semio_framework_async_macros::async_test]
async fn dragging_a_corner_handle_resizes_the_frame_in_one_undo_step() {
    let mut app = layout_app_with_registry().await;
    let before = bounds(&app, "frame-1");
    gesture(&mut app, "", [30.0, 30.0], [30.0, 30.0]).await;
    let rows = gesture(&mut app, "", [50.0, 50.0], [90.0, 80.0]).await;
    assert_eq!(rows.len(), 1, "one gesture, one history row: {rows:?}");
    assert_eq!(bounds(&app, "frame-1"), [before[0], before[1], before[2] + 40.0, before[3] + 30.0, before[4]]);
    host(&mut app, "", "undo", None).await;
    assert_eq!(bounds(&app, "frame-1"), before);
    app.close_fixture();
}

#[semio_framework_async_macros::async_test]
async fn a_marquee_from_the_empty_page_selects_without_editing() {
    let mut app = layout_app_with_registry().await;
    let before = frames(&app);
    let rows = gesture(&mut app, "", [2.0, 2.0], [100.0, 60.0]).await;
    assert!(rows.is_empty(), "{rows:?}");
    assert_eq!(selected(&mut app).await, vec!["frame-1".to_string()]);
    assert_eq!(frames(&app), before);
    app.close_fixture();
}

#[semio_framework_async_macros::async_test]
async fn a_streamed_rotate_handle_turns_the_frame_in_one_undo_step() {
    let mut app = layout_app_with_registry().await;
    let before = bounds(&app, "frame-1");
    gesture(&mut app, "", [30.0, 30.0], [30.0, 30.0]).await;
    let turn = |phase: &str| Some(json!({ "ids": ["frame-1"], "ax": 0, "ay": 0, "az": 1, "angle": 0.25, "phase": phase }));
    let mut rows = host(&mut app, "", "streamRotateSelection", turn("stream")).await;
    rows.extend(host(&mut app, "", "rotateSelection", turn("commit")).await);
    assert_eq!(rows.len(), 1, "one gesture, one history row: {rows:?}");
    assert_ne!(bounds(&app, "frame-1")[4], before[4]);
    host(&mut app, "", "undo", None).await;
    assert_eq!(bounds(&app, "frame-1"), before);
    app.close_fixture();
}

#[semio_framework_async_macros::async_test]
async fn every_draw_tool_draws_one_frame_in_one_undo_step() {
    for (tool, kind) in [("drawRectangle", "rect"), ("drawText", "text"), ("drawImage", "image")] {
        let mut app = layout_app_with_registry().await;
        let before = frames(&app);
        let rows = gesture(&mut app, tool, [250.0, 300.0], [330.0, 360.0]).await;
        assert_eq!(rows.len(), 1, "{kind}: one gesture, one history row: {rows:?}");
        let after = frames(&app);
        assert_eq!(after.len(), before.len() + 1, "{kind}");
        assert_eq!(after.last().map(Frame::kind_str), Some(kind));
        host(&mut app, "", "undo", None).await;
        assert_eq!(frames(&app), before, "{kind}");
        app.close_fixture();
    }
}

#[semio_framework_async_macros::async_test]
async fn a_double_click_opens_the_text_field_which_types_and_closes() {
    let mut app = layout_app_with_registry().await;
    let at = [196.0, 240.0];
    gesture(&mut app, "", at, at).await;
    gesture(&mut app, "", at, at).await;
    let click = sample(at, false);
    host(&mut app, "", "canvasDoubleClick", Some(json!({ "x": click["x"], "y": click["y"], "width": SURFACE.0, "height": SURFACE.1 }))).await;
    let edit = session(&mut app).filter(|edit| edit.open).expect("the double click opens the text field");
    host(&mut app, "", "textEditInput", Some(json!({ "id": edit.id, "value": "Typed" }))).await;
    let content = app.0.snapshot().expect("projection").stories.iter().find(|story| story.id == "story-1").map(|story| story.content.clone());
    assert_eq!(content.as_deref(), Some("Typed"));
    host(&mut app, "", "textEditCancel", Some(json!({ "id": edit.id }))).await;
    assert!(!session(&mut app).is_some_and(|edit| edit.open), "escape closes the text field");
    app.close_fixture();
}

#[test]
fn every_declared_kind_allows_what_its_command_publishes() {
    let definition = create_layout_app();
    let actions = || definition.actions.iter().chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter()));
    let kind = |id: &str| actions().find(|row| row.id == id).map(|row| row.kind).or_else(|| definition.commands.iter().find(|row| row.id == id).map(|row| row.kind));
    let writing = layout_document_writing_tool_ids();
    assert!(writing.contains(&"canvasPointerUp") && writing.iter().all(|id| LAYOUT_RETAINED_TOOL_IDS.contains(id) || id.starts_with("import")), "{writing:?}");
    for id in writing {
        let declared = kind(id).unwrap_or_else(|| panic!("{id} is undeclared"));
        assert!(!matches!(declared, ActionKind::View | ActionKind::Shell), "{id} writes the document but is declared {declared:?}");
    }
}
