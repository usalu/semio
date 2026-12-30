//! 🧵️ Mounted sequences route gestures to a window and edits to the app that owns it.

use super::{mounted, object, select, Mounted};
use crate::context::{committed_edits, render, settle, INSTANCE};
use semio_plugin::artifact_app_laws::{dispatch_fixture_action, meta};
use semio_plugin::{ActionMeta, MountedOwnerPolicyV1, ViewModel, ViewWindowInstance};
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_UV_CANVAS_EXTENT;
use serde_json::{json, Value};

const UV: &str = "lowpoly-uv";
const MAIN: &str = "lowpoly-main";

fn fixture() -> Value {
    serde_json::from_str(include_str!("sequences.json")).expect("sequence fixture")
}

enum Armed {
    Tool(&'static str),
    Utility(&'static str),
}

/// 🪟️ Projects an app tool or the addressed window's utility into a dispatch.
fn view(window: &str, armed: Armed) -> ActionMeta {
    let (active_tool_id, active_utility_id) = match armed {
        Armed::Tool(id) => (Some(id.into()), None),
        Armed::Utility(id) => (None, Some(id.into())),
    };
    let mut action = meta("local");
    assert_eq!(action.instance_id, INSTANCE);
    action.view_state = Some(std::sync::Arc::new(ViewModel {
        window_id: Some(window.into()),
        window_instances: [MAIN, UV].map(|id| ViewWindowInstance { id: id.into(), window_kind_id: id.into() }).to_vec(),
        active_tool_id,
        active_utility_id,
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }));
    action
}

/// 📨️ Sends one verb until it is answered, leaving its typed operation unsettled; a refusal is returned.
async fn send(app: &mut Mounted, action: &str, args: Value, from: &ActionMeta) -> Result<(), String> {
    let args = semio_framework_value::DslValue::from(&args);
    dispatch_fixture_action(&mut app.0, action, Some(args), from, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)
        .await
        .map(|_| ())
        .map_err(|failure| failure.primary.message().to_string())
}

async fn render_window(app: &mut Mounted, meta: &ActionMeta) -> String {
    let view = meta.view_state.as_ref().unwrap().clone();
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, "lowpoly.play.uv", &view, app.1.cx()).await.expect("UV render")
}

/// 🎯️ Sends one verb and settles what it published.
async fn run(app: &mut Mounted, action: &str, args: Value, from: &ActionMeta) {
    send(app, action, args, from).await.unwrap_or_else(|refusal| panic!("{action} refused: {refusal}"));
    settle(app, action).await;
}

async fn history(app: &mut Mounted, verb: &str) {
    crate::context::act(app, verb, json!({})).await;
}

fn pixels(app: &Mounted) -> Vec<u8> {
    object(app, "obj-1").paint_layers[0].materialized_pixels(256).expect("canonical paint layer")
}

/// 📍️ The canvas world point of the share `[right, down]` of the texture square.
fn canvas_point(share: [f64; 2]) -> [f64; 2] {
    share.map(|value| (value - 0.5) * f64::from(LOWPOLY_UV_CANVAS_EXTENT))
}

fn stroke_points() -> Vec<[f64; 2]> {
    let stroke = &fixture()["stroke"];
    let end = |key: &str| [stroke[key][0].as_f64().expect("share"), stroke[key][1].as_f64().expect("share")];
    let (from, to, moves) = (end("from"), end("to"), stroke["moves"].as_u64().expect("moves"));
    (0..=moves).map(|step| step as f64 / moves as f64).map(|along| canvas_point([from[0] + (to[0] - from[0]) * along, from[1] + (to[1] - from[1]) * along])).collect()
}

fn pointer(point: [f64; 2]) -> Value {
    json!({ "surfaceId": "lowpoly.play.uv", "x": point[0], "y": point[1] })
}

fn moved(point: [f64; 2]) -> Value {
    json!({ "surfaceId": "lowpoly.play.uv", "x": point[0], "y": point[1], "samples": [point] })
}

fn released(cancelled: bool) -> Value {
    json!({ "surfaceId": "lowpoly.play.uv", "cancelled": cancelled })
}

/// 🖱️ A press, every move and the release on the UV canvas, each settled before the next.
async fn drag(app: &mut Mounted, from: &ActionMeta) {
    let points = stroke_points();
    run(app, "canvasPointerDown", pointer(points[0]), from).await;
    for point in &points[1..] {
        run(app, "canvasPointerMove", moved(*point), from).await;
    }
    run(app, "canvasPointerUp", released(false), from).await;
}

/// 🎥️ Entering paint mode moves the UV view, which is kept; a refused verb leaves the next one a clean slate.
#[semio_framework_async_macros::async_test]
async fn the_uv_camera_is_kept_and_a_refused_verb_does_not_break_the_next() {
    let mut app = mounted();
    let brush = view(UV, Armed::Tool("brush"));
    let framed = render_window(&mut app, &brush).await;
    run(&mut app, "setCamera", fixture()["camera"].clone(), &brush).await;
    let panned = render_window(&mut app, &brush).await;
    assert_ne!(panned, framed, "the view shows the stored pan and zoom");
    run(&mut app, "cameraView", json!({ "view": "fitUv" }), &brush).await;
    assert_ne!(render_window(&mut app, &brush).await, panned, "fitting drops the stored pan and zoom");
    assert!(send(&mut app, "setCamera", fixture()["refused"].clone(), &brush).await.is_err(), "a pose that does not decode is refused");
    let before = pixels(&app);
    drag(&mut app, &brush).await;
    assert_ne!(pixels(&app), before, "the stroke after a refusal paints");
}

#[semio_framework_async_macros::async_test]
async fn a_uv_stroke_of_many_moves_is_one_edit_with_undo_and_redo() {
    let mut app = mounted();
    let before = pixels(&app);
    let edits = committed_edits(&mut app).await;
    drag(&mut app, &view(UV, Armed::Tool("brush"))).await;
    let painted = pixels(&app);
    assert_ne!(painted, before);
    assert_eq!(committed_edits(&mut app).await, edits + 1);
    history(&mut app, "undo").await;
    assert_eq!(pixels(&app), before);
    history(&mut app, "redo").await;
    assert_eq!(pixels(&app), painted);
}

/// 🚥️ Moves and the release arrive while the press and earlier moves are still unsettled.
#[semio_framework_async_macros::async_test]
async fn a_uv_stroke_with_queued_moves_is_one_edit() {
    let mut app = mounted();
    let brush = view(UV, Armed::Tool("brush"));
    let before = pixels(&app);
    let edits = committed_edits(&mut app).await;
    let points = stroke_points();
    send(&mut app, "canvasPointerDown", pointer(points[0]), &brush).await.expect("press");
    for point in &points[1..] {
        send(&mut app, "canvasPointerMove", moved(*point), &brush).await.expect("move");
    }
    send(&mut app, "canvasPointerUp", released(false), &brush).await.expect("release");
    settle(&mut app, "queued stroke").await;
    assert_ne!(pixels(&app), before);
    assert_eq!(committed_edits(&mut app).await, edits + 1);
}

#[semio_framework_async_macros::async_test]
async fn a_stroke_in_the_model_view_is_one_edit() {
    let mut app = mounted();
    let brush = view(MAIN, Armed::Tool("brush"));
    let before = pixels(&app);
    let edits = committed_edits(&mut app).await;
    for step in 0..12 {
        run(&mut app, "paintAt", json!({ "objectId": "obj-1", "u": 0.3 + f64::from(step) * 0.02, "v": 0.5, "phase": "stream" }), &brush).await;
    }
    run(&mut app, "paintAt", json!({ "phase": "commit" }), &brush).await;
    let painted = pixels(&app);
    assert_ne!(painted, before);
    assert_eq!(committed_edits(&mut app).await, edits + 1);
    history(&mut app, "undo").await;
    assert_eq!(pixels(&app), before);
    history(&mut app, "redo").await;
    assert_eq!(pixels(&app), painted);
}

/// 🎨️ The committed colour of the first layer of `obj-1` at the texture coordinate `[u, v]`.
fn texel(app: &Mounted, uv: [f32; 2]) -> Vec<u8> {
    let (x, y) = semio_s_artifact_lowpoly_lowpoly_model::paint_texture::paint_pixel(256, uv[0], uv[1]);
    let at = (y as usize * 256 + x as usize) * 4;
    pixels(app)[at..at + 4].to_vec()
}

#[semio_framework_async_macros::async_test]
async fn a_fast_drag_across_the_flat_texture_stays_one_line() {
    let mut app = mounted();
    let brush = view(UV, Armed::Tool("brush"));
    crate::context::command(&mut app, "paintColor", json!({ "value": "#ff0000" })).await;
    let before = texel(&app, [0.5, 0.5]);
    run(&mut app, "canvasPointerDown", pointer(canvas_point([0.2, 0.5])), &brush).await;
    run(&mut app, "canvasPointerMove", moved(canvas_point([0.8, 0.5])), &brush).await;
    run(&mut app, "canvasPointerUp", released(false), &brush).await;
    assert_ne!(texel(&app, [0.5, 0.5]), before, "the gap between two far samples is painted");
}

#[test]
fn only_a_drag_across_the_flat_texture_fills_the_gaps_to_the_held_stroke() {
    let held = semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation::ApplyPaintStroke(semio_s_artifact_lowpoly_lowpoly_mut_paint::apply_paint_stroke::ApplyPaintStroke { object_id: "obj-1".into(), layer_index: 0, eraser: false, color: [1.0, 0.0, 0.0], radius: 4.0, hardness: 1.0, opacity: 1.0, spacing: 0.1, square: false, points: vec![[0.2, 0.5]], layer_id: None, surface: false });
    let far = [(0.8, 0.5)];
    let joined = semio_s_artifact_lowpoly_lowpoly_editor::joined_points(Some(&held), false, &far);
    assert!(joined.len() > 1 && joined.last() == Some(&far[0]), "{joined:?}");
    assert!(std::iter::once((0.2, 0.5)).chain(joined.iter().copied()).collect::<Vec<_>>().windows(2).all(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1) <= 0.2 + 1e-6), "{joined:?}");
    assert_eq!(semio_s_artifact_lowpoly_lowpoly_editor::joined_points(Some(&held), true, &far), far, "a stroke over the model keeps its points");
    assert_eq!(semio_s_artifact_lowpoly_lowpoly_editor::joined_points(None, false, &far), far, "a stroke that opens keeps its points");
}

#[semio_framework_async_macros::async_test]
async fn escape_and_pointer_cancel_drop_the_open_stroke() {
    let mut app = mounted();
    let brush = view(UV, Armed::Tool("brush"));
    let before = pixels(&app);
    let edits = committed_edits(&mut app).await;
    let points = stroke_points();
    for escaped in [true, false] {
        run(&mut app, "canvasPointerDown", pointer(points[0]), &brush).await;
        run(&mut app, "canvasPointerMove", moved(points[8]), &brush).await;
        if escaped {
            run(&mut app, "canvasEscape", json!({ "surfaceId": "lowpoly.play.uv" }), &brush).await;
            run(&mut app, "canvasPointerMove", moved(points[16]), &brush).await;
            run(&mut app, "canvasPointerUp", released(false), &brush).await;
        } else {
            run(&mut app, "canvasPointerUp", released(true), &brush).await;
        }
        assert_eq!(pixels(&app), before, "escaped: {escaped}");
        assert_eq!(committed_edits(&mut app).await, edits, "escaped: {escaped}");
    }
}

#[semio_framework_async_macros::async_test]
async fn eraser_fill_and_eyedropper_on_the_uv_canvas() {
    let mut app = mounted();
    let before = pixels(&app);
    let edits = committed_edits(&mut app).await;
    let centre = pointer(canvas_point([0.5, 0.5]));
    let fill = view(UV, Armed::Tool("fill"));
    crate::context::command(&mut app, "paintColor", json!({ "value": "#ff0000" })).await;
    run(&mut app, "canvasPointerDown", centre.clone(), &fill).await;
    run(&mut app, "canvasPointerUp", released(false), &fill).await;
    let filled = pixels(&app);
    assert_ne!(filled, before);
    assert_eq!(committed_edits(&mut app).await, edits + 1);

    crate::context::command(&mut app, "paintColor", json!({ "value": "#00ff00" })).await;
    let dropper = view(UV, Armed::Tool("eyedropper"));
    run(&mut app, "canvasPointerDown", centre.clone(), &dropper).await;
    run(&mut app, "canvasPointerUp", released(false), &dropper).await;
    run(&mut app, "canvasPointerDown", centre.clone(), &fill).await;
    run(&mut app, "canvasPointerUp", released(false), &fill).await;
    assert_eq!(pixels(&app), filled, "the sampled red fills red with red");
    assert_eq!(committed_edits(&mut app).await, edits + 1);

    drag(&mut app, &view(UV, Armed::Tool("eraser"))).await;
    assert_ne!(pixels(&app), filled);
    assert_eq!(committed_edits(&mut app).await, edits + 2);
    history(&mut app, "undo").await;
    assert_eq!(pixels(&app), filled);
}

fn first_vertex(app: &Mounted) -> [f64; 3] {
    let mesh = object(app, "obj-1").mesh_state.expect("managed mesh").into_mesh().expect("mesh");
    mesh.vertex_position(semio_framework_3d::mesh::VertexId(0)).expect("vertex").0.map(f64::from)
}

#[semio_framework_async_macros::async_test]
async fn a_gumball_drag_of_many_ticks_moves_the_object_by_their_sum() {
    let mut app = mounted();
    let gumball = fixture()["gumball"].clone();
    let row = semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id("obj-1");
    crate::context::act(&mut app, "interactionSelect", select(&[("object", &row)])).await;
    let start = first_vertex(&app);
    for _ in 0..gumball["ticks"].as_u64().expect("ticks") {
        crate::context::command(&mut app, "translateSelection", json!({ "mode": "mesh", "ids": [row], "dx": gumball["dx"], "dy": 0.0, "dz": 0.0 })).await;
    }
    let end = first_vertex(&app);
    let travelled = (0..3).map(|axis| (end[axis] - start[axis]).powi(2)).sum::<f64>().sqrt();
    assert!((travelled - gumball["travelled"].as_f64().expect("travelled")).abs() < 1e-3, "{travelled}");
}

#[semio_framework_async_macros::async_test]
async fn a_modal_extrude_confirms_once_and_cancels_without_a_trace() {
    let mut app = mounted();
    let values = fixture()["extrude"]["values"].as_array().expect("values").clone();
    let main = view(MAIN, Armed::Utility("move"));
    let faces = |app: &Mounted| super::face_count(&object(app, "obj-1"));
    crate::context::act(&mut app, "interactionSelect", select(&[("face", "lowpoly-document.obj-1.face.0")])).await;
    let (before, edits) = (faces(&app), committed_edits(&mut app).await);
    for ending in ["cancelOperation", "canvasEscape", "confirmOperation"] {
        run(&mut app, "startOperation", json!({ "kind": "extrude" }), &main).await;
        for value in &values {
            run(&mut app, "updateOperation", json!({ "value": value }), &main).await;
        }
        assert_eq!(committed_edits(&mut app).await, edits, "{ending}: the preview is no edit");
        run(&mut app, ending, json!({}), &main).await;
        if ending != "confirmOperation" {
            assert_eq!((faces(&app), committed_edits(&mut app).await), (before, edits), "{ending}");
        }
    }
    assert!(faces(&app) > before);
    assert_eq!(committed_edits(&mut app).await, edits + 1);
    history(&mut app, "undo").await;
    assert_eq!(faces(&app), before);
}


#[semio_framework_async_macros::async_test]
async fn a_hidden_object_remains_in_the_artifact_panel_and_can_be_shown_again() {
    let mut app = mounted();
    crate::context::command(&mut app, "toggleObjectHidden", json!({ "objectId": "obj-1" })).await;
    let hidden = render(&mut app, "lowpoly.play.artifact").await;
    assert!(hidden.contains("lowpoly-document.obj-1"), "hidden object row is present: {hidden}");
    assert!(hidden.contains("eye-off") && hidden.contains("toggleObjectHidden"), "the row offers Show: {hidden}");
    crate::context::command(&mut app, "toggleObjectHidden", json!({ "objectId": "obj-1" })).await;
    let shown = render(&mut app, "lowpoly.play.artifact").await;
    assert!(shown.contains("lowpoly-document.obj-1") && !shown.contains("eye-off"), "the object can be shown again: {shown}");
}
