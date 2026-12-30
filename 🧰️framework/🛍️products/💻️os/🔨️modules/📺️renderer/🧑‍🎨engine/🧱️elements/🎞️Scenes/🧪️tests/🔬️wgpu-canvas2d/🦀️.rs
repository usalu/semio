use semio_renderer_wgpu_contracts::{fixture_scene_pointer_target, framework_widget_context};
use semio_renderer_wgpu_frame_actions::collect_fixture_actions;
use semio_renderer_wgpu_host_base::app_now_ms;
use semio_renderer_wgpu_scene_canvas2d::{CANVAS2D_SELECTION_GLOW, CANVAS2D_SELECTION_RING, CANVAS_2D_EMPTY_LABEL, apply_canvas_framing, render_canvas_2d};
use semio_renderer_wgpu_scene_render::{cancel_canvas_pointer_gesture_for, canvas_catalogue_drop_into, canvas_pointer_button_into, canvas_pointer_move_into, canvas_pointer_terminal_step, canvas_state_snapshot, canvas_wheel_into};
use semio_renderer_wgpu_scene_state::{CANVAS_CATALOGUE_HOVER, CANVAS_GESTURE, CanvasCatalogueHover, CanvasGestureSlots, SCENE_CAMERA_DISPATCH_CAPACITY, SCENE_CAMERA_DISPATCH_DEADLINES_MS, SCENE_CAMERA_DISPATCH_FAULT, SCENE_STATE, SCENE_SURFACE_RETIREMENT, SceneCameraDispatchCursor, SceneCameraDispatchStep, SceneModifiers, Viewport, camera_fixture_grant, camera_fixture_lease, clear_camera_fixture, close_retired_scene_surface_one, mount_scene_identity, mutate_scene_state, retire_scene_identity, scene_camera_action, scene_state, schedule_scene_camera_dispatch, sweep_expired_scene_camera_dispatches};
use semio_renderer_wgpu_ui_engine::retained_ui_engine::canvas_catalogue_drop;
use semio_renderer_wgpu_scene_state::{RASTER_FIXTURE_GRANT, pending_raster_fixture_caller};
use serde_json::{Value, json};
use std::collections::HashMap;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_declaration::ui::{SurfaceKind, UiComponentSceneNode, UiPresence};
use semio_ui_theme::Theme;

#[test]
fn removed_scene_returns_its_credit_only_after_nested_retirement_and_preserves_the_successor() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let mut caller = pending_raster_fixture_caller();
    let mut owner = fixture_scene_pointer_target("nested-close-window", "nested-close-surface", "old-mount");
    owner.kind = SurfaceKind::Canvas2d;
    assert!(mount_scene_identity(&owner));
    SCENE_STATE.with(|cell| {
        let mut states = cell.borrow_mut();
        let state = states.get_mut(&owner.surface_id).unwrap();
        state.ink_overrides.insert("retiring-block".into(), json!({"children": [{"text": "retained nested payload"}, [1, 2, 3]]}));
        state.selected_ids.insert("selected".into());
        state.vfs_expanded_ids.insert("folder".into());
        state.scroll_offsets.insert("column".into(), 20.0);
        state.map_marquee_points.push((1.0, 2.0));
    });
    assert!(retire_scene_identity(&owner));
    assert_eq!(SCENE_STATE.with(|cell| cell.borrow().external_reservations), 1);
    let mut successor = owner.clone();
    successor.component_generation += 1;
    assert!(!mount_scene_identity(&successor));
    assert!(caller.refreshed_turn(RASTER_FIXTURE_GRANT, close_retired_scene_surface_one).unwrap());
    assert_eq!(SCENE_STATE.with(|cell| cell.borrow().external_reservations), 1);
    for _ in 0..262_144 {
        if !caller.refreshed_turn(RASTER_FIXTURE_GRANT, close_retired_scene_surface_one).unwrap() {
            break;
        }
    }
    assert!(SCENE_SURFACE_RETIREMENT.with(|cell| cell.borrow().is_none()));
    assert_eq!(SCENE_STATE.with(|cell| cell.borrow().external_reservations), 0);
    assert!(mount_scene_identity(&successor));
    assert!(!retire_scene_identity(&owner));
    assert_eq!(SCENE_STATE.with(|cell| cell.borrow().get(&successor.surface_id).and_then(|state| state.mount_owner.clone())), Some(successor.clone()));
    assert!(retire_scene_identity(&successor));
    for _ in 0..262_144 {
        if !caller.refreshed_turn(RASTER_FIXTURE_GRANT, close_retired_scene_surface_one).unwrap() {
            break;
        }
    }
    assert!(!SCENE_STATE.with(|cell| cell.borrow().contains_key(&owner.surface_id)));
    caller.retire(RASTER_FIXTURE_GRANT);
}

#[test]
fn a_second_component_retirement_yields_before_detaching_its_live_owner() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let mut caller = pending_raster_fixture_caller();
    let mut first = fixture_scene_pointer_target("retirement-window", "retirement-document-a", "scene-a");
    first.kind = SurfaceKind::Canvas2d;
    first.host_id = "retirement-host-a".into();
    let mut second = fixture_scene_pointer_target("retirement-window", "retirement-document-b", "scene-b");
    second.kind = SurfaceKind::Canvas2d;
    second.host_id = "retirement-host-b".into();
    assert!(mount_scene_identity(&first));
    assert!(mount_scene_identity(&second));
    assert!(retire_scene_identity(&first));
    assert!(!retire_scene_identity(&second));
    assert_eq!(SCENE_STATE.with(|cell| cell.borrow().get(&second.host_id).and_then(|state| state.mount_owner.clone())), Some(second.clone()));
    for _ in 0..262_144 {
        if !caller.refreshed_turn(RASTER_FIXTURE_GRANT, close_retired_scene_surface_one).unwrap() {
            break;
        }
    }
    assert!(retire_scene_identity(&second));
    for _ in 0..262_144 {
        if !caller.refreshed_turn(RASTER_FIXTURE_GRANT, close_retired_scene_surface_one).unwrap() {
            break;
        }
    }
    caller.retire(RASTER_FIXTURE_GRANT);
}

fn canvas_scene(surface_id: &str, layers_json: String) -> UiComponentSceneNode {
    UiComponentSceneNode {
        host_id: surface_id.into(),
        surface_id: surface_id.into(),
        controller_id: "controller".into(),
        component_kind: SurfaceKind::Canvas2d,
        pane_id: None,
        binding_id: None,
        presence: UiPresence::default(),
        canvas_2d: Some(semio_ui_scene_plane::Canvas2dScene { framing: None, camera_x: 0.0, camera_y: 0.0, zoom: 1.0, layers_json, snapshot: None, tool_run_trace: None, raster_sources_json: None, selection_outline_json: None, overlay_layers_json: None, lanes: Vec::new() }),
        world_3d: None,
        node_graph: None,
        text_editor: None,
        table: None,
        paint_2d: None,
        virtual_file_system: None,
        tiled_map: None,
        board2d: None,
        icon_render: None,
        ink_canvas: None,
        graph_timeline: None,
        diff_view: None,
        event_feed: None,
        block_list: None,
        menu: None,
    }
}

fn canvas_camera_gesture_fixture() -> Value {
    serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🧭️canvas2d-camera-gestures/🔣️.json")).expect("shared Canvas2d camera gesture fixture")
}

fn board_snapshot_camera(value: &Value) -> Viewport {
    Viewport { x: value["x"].as_f64().unwrap() as f32, y: value["y"].as_f64().unwrap() as f32, zoom: value["zoom"].as_f64().unwrap() as f32 }
}

fn seed_catalogue_hover(scene: &UiComponentSceneNode) {
    CANVAS_CATALOGUE_HOVER.with(|cell| {
        *cell.borrow_mut() = Some(CanvasCatalogueHover {
            window_id: "canvas-catalogue-terminal-window".into(),
            document_generation: 7,
            host_id: scene.host_id.clone(),
            surface_id: scene.surface_id.clone(),
            controller_id: scene.controller_id.clone(),
            last_x: 0.0,
            last_y: 0.0,
            last_dispatch_ms: 0.0,
            cancellation_requested: false,
        });
    });
}

fn catalogue_actions(input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Vec<ActionDescriptor> {
    collect_fixture_actions(input)
}

#[test]
fn catalogue_drop_publishes_one_terminal_leave_drop_slice_and_preserves_raw_payload() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🛒️canvas-catalogue-terminal/🔣️.json")).expect("shared catalogue terminal fixture");
    let mut scene = canvas_scene(fixture["surface"]["id"].as_str().unwrap(), "[]".into());
    scene.controller_id = fixture["surface"]["controllerId"].as_str().unwrap().into();
    let inner = Rect::new(0.0, 0.0, fixture["surface"]["width"].as_f64().unwrap() as f32, fixture["surface"]["height"].as_f64().unwrap() as f32);

    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["terminal"] != "nonCatalogue") {
        seed_catalogue_hover(&scene);
        let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
        let point = &row["point"];
        let accepted = canvas_catalogue_drop_into(&scene, inner, "canvas-catalogue-terminal-window", 7, point["x"].as_f64().unwrap() as f32, point["y"].as_f64().unwrap() as f32, row["rawPayload"].as_str().unwrap(), &mut input)
            .expect("terminal action batch admits");
        assert_eq!(accepted, row["terminal"] != "empty");
        let actions = catalogue_actions(&mut input);
        assert_eq!(actions.iter().map(|action| action.action.as_str()).collect::<Vec<_>>(), row["expectedActions"].as_array().unwrap().iter().map(|action| action.as_str().unwrap()).collect::<Vec<_>>());
        if let Some(drop) = actions.iter().find(|action| action.action == "canvasDrop") {
            let args = Value::from(drop.args.as_ref().unwrap());
            assert_eq!(args["dragData"], row["rawPayload"], "malformed catalogue text stays byte-for-byte owned by the application decoder");
            assert_eq!(args["x"].as_f64(), point["x"].as_f64());
            assert_eq!(args["y"].as_f64(), point["y"].as_f64());
        }
        assert!(CANVAS_CATALOGUE_HOVER.with(|cell| cell.borrow().is_none()), "a published terminal slice clears the hover owner");
    }
}

#[test]
fn catalogue_drop_refusal_keeps_hover_and_never_publishes_a_partial_pair() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let scene = canvas_scene("canvas-catalogue-refusal", "[]".into());
    let inner = Rect::new(0.0, 0.0, 320.0, 200.0);
    seed_catalogue_hover(&scene);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    for index in 0..semio_ui_action::ACTION_QUEUE_ITEM_CAPACITY - 1 {
        let action = format!("occupied-{index}");
        let bytes = semio_ui_action::checked_action_string_bytes(&["fixture", action.as_str()]).unwrap();
        input.reserve_action("fixture", &action, bytes).unwrap().publish().unwrap();
    }
    assert_eq!(canvas_catalogue_drop_into(&scene, inner, "canvas-catalogue-terminal-window", 7, 73.0, 41.0, "{\"kind\":\"rect\"}", &mut input), Err(semio_ui_action::BoundedActionFault::ItemCredits),);
    assert!(CANVAS_CATALOGUE_HOVER.with(|cell| cell.borrow().is_some()), "refusal retains the terminal hover owner for a bounded retry");
    let first = input.take_action_step().unwrap().unwrap().into_descriptor().unwrap();
    assert_eq!(first.action, "occupied-0", "refusal leaves the pre-existing FIFO unchanged and publishes neither terminal member");
    assert!(canvas_catalogue_drop_into(&scene, inner, "canvas-catalogue-terminal-window", 7, 73.0, 41.0, "{\"kind\":\"rect\"}", &mut input).unwrap());
    let actions = catalogue_actions(&mut input);
    assert_eq!(actions[actions.len() - 2..].iter().map(|action| action.action.as_str()).collect::<Vec<_>>(), ["canvasDragLeave", "canvasDrop"]);
    assert!(CANVAS_CATALOGUE_HOVER.with(|cell| cell.borrow().is_none()));
}

#[test]
fn foreign_drop_is_inert_and_does_not_consume_the_catalogue_hover_owner() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let scene = canvas_scene("canvas-catalogue-foreign", "[]".into());
    seed_catalogue_hover(&scene);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let drag_data = std::collections::HashMap::from([("text/plain".to_string(), "foreign".to_string())]);
    assert!(!canvas_catalogue_drop("unpublished-window", 10.0, 10.0, &drag_data, &mut input));
    assert!(catalogue_actions(&mut input).is_empty());
    assert!(CANVAS_CATALOGUE_HOVER.with(|cell| cell.borrow().is_some()));
    CANVAS_CATALOGUE_HOVER.with(|cell| *cell.borrow_mut() = None);
}

/// 🖊️ A shape-selection ring should be tinted amber (matching `drawBoundsLayer`'s hardcoded
/// `"rgba(251, 191, 36, ...)"` literals in `canvas-2d-host.tsx`), not `theme.accent` (the app's
/// red/crimson design token) — see `CANVAS2D_SELECTION_RING`/`CANVAS2D_SELECTION_GLOW`.
#[test]
fn selected_shape_draws_the_amber_ring_and_glow_not_theme_accent() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let layers = json!([{ "kind": "rectangle", "id": "r1", "x": 10.0, "y": 10.0, "width": 40.0, "height": 20.0, "selected": true }]);
    let node = canvas_scene("s1", layers.to_string());
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let mut scroll = HashMap::new();
    let mut collapsed = HashMap::new();
    let mut selects = HashMap::new();
    {
        let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
        render_canvas_2d(&node, Rect::new(0.0, 0.0, 400.0, 300.0), &mut ctx, None);
    }
    let vertex_colors: Vec<[f32; 4]> = draw.layers.iter().flat_map(|layer| layer.vector_vertices.iter()).map(|v| v.color).collect();
    let ring = CANVAS2D_SELECTION_RING;
    let glow = CANVAS2D_SELECTION_GLOW;
    assert!(vertex_colors.contains(&[ring.r, ring.g, ring.b, ring.a]), "expected the crisp amber ring color among vertices, got {vertex_colors:?}");
    assert!(vertex_colors.contains(&[glow.r, glow.g, glow.b, glow.a]), "expected the soft amber glow color among vertices, got {vertex_colors:?}");
    assert!(!vertex_colors.contains(&[theme.accent.r, theme.accent.g, theme.accent.b, theme.accent.a]), "the selection ring must no longer use theme.accent (the app's red/crimson token), got {vertex_colors:?}");
}

/// 🫙️ An empty layer list paints `"Empty canvas"`, the literal `canvas-2d-host.tsx`'s `renderFrame`
/// fills when `layers.length === 0` — the grid/checkerboard chrome pushes no glyphs, so the glyph
/// instance count IS the label.
#[test]
fn empty_layer_list_paints_the_react_empty_canvas_label() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let mut scroll = HashMap::new();
    let mut collapsed = HashMap::new();
    let mut selects = HashMap::new();
    {
        let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
        render_canvas_2d(&canvas_scene("empty-canvas-label", "[]".to_string()), Rect::new(0.0, 0.0, 400.0, 300.0), &mut ctx, None);
    }
    let glyphs = draw.layers.iter().flat_map(|layer| layer.ui_instances.iter()).filter(|instance| instance.params[2] == semio_ui_draw_contract::KIND_GLYPH).count();
    assert_eq!(glyphs, CANVAS_2D_EMPTY_LABEL.chars().count(), "an empty canvas paints exactly the label React paints, got {glyphs} glyphs");
}

/// 🕒️ `scene_camera_action`'s exact key names — `{surfaceId, camera: {x, y, zoom}}`, matching
/// `ink_set_camera_action`'s own shape (this crate's other camera-from-viewport builder).
#[test]
fn scene_camera_action_uses_surface_id_and_nested_camera_xyz_keys() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let action = scene_camera_action("s-cam-1", "controller-1", Viewport { x: 12.5, y: -3.0, zoom: 2.0 });
    assert_eq!(action.controller_id, "controller-1");
    assert_eq!(action.action, "setCamera");
    let args = action.args.expect("setCamera always carries args");
    assert_eq!(args.get("surfaceId").and_then(semio_framework::DslValue::as_str), Some("s-cam-1"));
    assert_eq!(args.get("camera").and_then(|value| value.get("x")).and_then(semio_framework::DslValue::as_f64), Some(12.5));
    assert_eq!(args.get("camera").and_then(|value| value.get("y")).and_then(semio_framework::DslValue::as_f64), Some(-3.0));
    assert_eq!(args.get("camera").and_then(|value| value.get("zoom")).and_then(semio_framework::DslValue::as_f64), Some(2.0));
}

#[test]
fn canvas2d_wheel_uses_the_react_factors_limits_and_exact_cursor_anchor() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let fixture = canvas_camera_gesture_fixture();
    let wheel = &fixture["wheel"];
    let surface = &fixture["surface"];
    let surface_id = surface["id"].as_str().unwrap();
    let node = canvas_scene(surface_id, "[]".to_string());
    let bounds = Rect::new(0.0, 0.0, surface["width"].as_f64().unwrap() as f32, surface["height"].as_f64().unwrap() as f32);
    let anchor_x = wheel["anchor"]["x"].as_f64().unwrap() as f32;
    let anchor_y = wheel["anchor"]["y"].as_f64().unwrap() as f32;
    let initial = board_snapshot_camera(&wheel["initialCamera"]);
    let world_x = (anchor_x - bounds.w * 0.5) / initial.zoom + initial.x;
    let world_y = (anchor_y - bounds.h * 0.5) / initial.zoom + initial.y;
    mutate_scene_state(surface_id, |state| state.viewport = initial);
    assert!(canvas_wheel_into(&node, bounds, anchor_x, anchor_y, wheel["zoomInDeltaY"].as_f64().unwrap() as f32));
    let zoomed_in = scene_state(surface_id).viewport;
    assert_eq!(zoomed_in.zoom, initial.zoom * wheel["zoomInFactor"].as_f64().unwrap() as f32);
    assert_eq!((anchor_x - bounds.w * 0.5) / zoomed_in.zoom + zoomed_in.x, world_x, "wheel zoom keeps the exact world x under the off-centre cursor");
    assert_eq!((anchor_y - bounds.h * 0.5) / zoomed_in.zoom + zoomed_in.y, world_y, "wheel zoom keeps the exact world y under the off-centre cursor");

    mutate_scene_state(surface_id, |state| state.viewport = initial);
    assert!(canvas_wheel_into(&node, bounds, anchor_x, anchor_y, wheel["zoomOutDeltaY"].as_f64().unwrap() as f32));
    assert_eq!(scene_state(surface_id).viewport.zoom, initial.zoom * wheel["zoomOutFactor"].as_f64().unwrap() as f32);
    let minimum = wheel["zoomMinimum"].as_f64().unwrap() as f32;
    mutate_scene_state(surface_id, |state| state.viewport = Viewport { zoom: minimum, ..initial });
    assert!(canvas_wheel_into(&node, bounds, anchor_x, anchor_y, wheel["zoomOutDeltaY"].as_f64().unwrap() as f32));
    assert_eq!(scene_state(surface_id).viewport.zoom, minimum);
    let maximum = wheel["zoomMaximum"].as_f64().unwrap() as f32;
    mutate_scene_state(surface_id, |state| state.viewport = Viewport { zoom: maximum, ..initial });
    assert!(canvas_wheel_into(&node, bounds, anchor_x, anchor_y, wheel["zoomInDeltaY"].as_f64().unwrap() as f32));
    assert_eq!(scene_state(surface_id).viewport.zoom, maximum);
}

fn assert_canvas_pan_case(case_id: &str) {
    let fixture = canvas_camera_gesture_fixture();
    let surface = &fixture["surface"];
    let row = fixture["panCases"].as_array().unwrap().iter().find(|row| row["id"] == case_id).unwrap();
    let surface_id = format!("{}-{case_id}", surface["id"].as_str().unwrap());
    let layers = json!([{ "role": "meta", "utility": row["activeUtility"] }]);
    let node = canvas_scene(&surface_id, layers.to_string());
    let bounds = Rect::new(0.0, 0.0, surface["width"].as_f64().unwrap() as f32, surface["height"].as_f64().unwrap() as f32);
    let initial = board_snapshot_camera(&fixture["wheel"]["initialCamera"]);
    mutate_scene_state(&surface_id, |state| state.viewport = initial);
    clear_camera_fixture(camera_fixture_grant());
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    let start_x = row["start"]["x"].as_f64().unwrap() as f32;
    let start_y = row["start"]["y"].as_f64().unwrap() as f32;
    let end_x = row["end"]["x"].as_f64().unwrap() as f32;
    let end_y = row["end"]["y"].as_f64().unwrap() as f32;
    let button = row["button"].as_i64().unwrap() as i16;
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    assert!(canvas_pointer_button_into(&node, bounds, ui_render::PointerId(1), "canvas2d-camera-window", 1, start_x, start_y, true, button, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&node, bounds, ui_render::PointerId(1), "canvas2d-camera-window", 1, end_x, end_y, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, ui_render::PointerId(1), "canvas2d-camera-window", 1, end_x, end_y, false, button, SceneModifiers::default(), &mut input).unwrap());
    let actions = catalogue_actions(&mut input);
    assert_eq!(
        actions.iter().map(|action| action.action.as_str()).collect::<Vec<_>>(),
        row["expectedActions"].as_array().unwrap().iter().map(|action| action.as_str().unwrap()).collect::<Vec<_>>(),
        "{case_id} publishes exactly React's document-action sequence"
    );
    let expected = board_snapshot_camera(&row["expectedCamera"]);
    let actual = scene_state(&surface_id).viewport;
    assert_eq!((actual.x, actual.y, actual.zoom), (expected.x, expected.y, expected.zoom), "{case_id} owns React's exact camera");
    let camera_actions = sweep_expired_scene_camera_dispatches(app_now_ms() + 400.0);
    assert_eq!(
        camera_actions.iter().any(|action| action.action == fixture["wheel"]["expectedAction"].as_str().unwrap() && action.args.as_ref().and_then(|args| args.get("surfaceId")).and_then(semio_framework::DslValue::as_str) == Some(surface_id.as_str())),
        row["expectedCameraAction"].as_bool().unwrap()
    );
}

#[test]
fn canvas2d_primary_drag_with_the_active_pan_utility_changes_only_the_camera() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    assert_canvas_pan_case("primary-active-pan");
}

#[test]
fn canvas2d_middle_drag_changes_only_the_camera() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    assert_canvas_pan_case("middle-button-pan");
}

#[test]
fn canvas2d_right_drag_remains_a_document_gesture_and_does_not_pan() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    assert_canvas_pan_case("right-button-gesture");
}

#[test]
fn canvas2d_middle_pan_cancellation_retires_locally_without_a_document_action() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = canvas_scene("canvas2d-middle-pan-cancel", "[]".to_string());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let pointer = ui_render::PointerId(17);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());

    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-middle-pan-window", 1, 40.0, 50.0, true, 1, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_state_snapshot(&node.surface_id).1);
    assert!(cancel_canvas_pointer_gesture_for(pointer, &mut input));
    assert!(catalogue_actions(&mut input).is_empty(), "React cancels a local camera pan without a document pointer action");
    assert!(!canvas_state_snapshot(&node.surface_id).1);
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(pointer).is_none()));
}

#[test]
fn foreign_pointer_cancel_preserves_the_canvas_gesture_owner() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = canvas_scene("canvas2d-pointer-owner", "[]".to_string());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let owner = ui_render::PointerId(77);
    let foreign = ui_render::PointerId(78);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());

    assert!(canvas_pointer_button_into(&node, bounds, owner, "canvas2d-owner-window", 1, 40.0, 50.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(!cancel_canvas_pointer_gesture_for(foreign, &mut input));
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(owner).is_some()));
    assert!(canvas_pointer_move_into(&node, bounds, owner, "canvas2d-owner-window", 1, 80.0, 90.0, SceneModifiers {shift:true,alt:true,ctrl:false,meta:false,click_count:0}, &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, owner, "canvas2d-owner-window", 1, 80.0, 90.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    let actions=catalogue_actions(&mut input);
    assert_eq!(actions.iter().map(|action|action.action.as_str()).collect::<Vec<_>>(),["canvasPointerDown","canvasPointerMove","canvasPointerUp"]);
    let args=Value::from(actions[1].args.as_ref().unwrap());
    assert_eq!(args["shift"],true);
    assert_eq!(args["alt"],true);
    let released=Value::from(actions[2].args.as_ref().unwrap());
    assert_eq!(released["shift"],false);
    assert_eq!(released["alt"],false);
}

#[test]
fn canvas_pointer_actions_carry_the_recorded_pen_pressure_and_none_without_a_pen() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = canvas_scene("canvas2d-pointer-pressure", "[]".to_string());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let pointer = ui_render::PointerId(79);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());

    semio_renderer_wgpu_scene_state::set_canvas_pen_pressure(Some(0.25));
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-pressure-window", 1, 40.0, 50.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    semio_renderer_wgpu_scene_state::set_canvas_pen_pressure(Some(0.5));
    assert!(canvas_pointer_move_into(&node, bounds, pointer, "canvas2d-pressure-window", 1, 80.0, 90.0, SceneModifiers::default(), &mut input).unwrap());
    semio_renderer_wgpu_scene_state::set_canvas_pen_pressure(None);
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-pressure-window", 1, 80.0, 90.0, false, 0, SceneModifiers::default(), &mut input).unwrap());

    let args: Vec<Value> = catalogue_actions(&mut input).iter().map(|action| Value::from(action.args.as_ref().unwrap())).collect();
    assert_eq!(args[0]["pressure"], 0.25);
    assert_eq!(args[1]["pressure"], 0.5);
    assert_eq!(args[1]["pressures"], serde_json::json!([0.5]));
    assert!(args[2].get("pressure").is_none() && args[2].get("pressures").is_none());
}

#[test]
fn two_canvas_documents_keep_independent_pointer_gestures() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let first = canvas_scene("canvas2d-pointer-first", "[]".to_string());
    let second = canvas_scene("canvas2d-pointer-second", "[]".to_string());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let first_pointer = ui_render::PointerId(77);
    let second_pointer = ui_render::PointerId(78);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());

    assert!(canvas_pointer_button_into(&first, bounds, first_pointer, "canvas2d-first-window", 1, 40.0, 50.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&second, bounds, second_pointer, "canvas2d-second-window", 1, 140.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(cancel_canvas_pointer_gesture_for(second_pointer, &mut input));
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(first_pointer).is_some()));
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(second_pointer).is_none()));
    assert!(canvas_pointer_move_into(&first, bounds, first_pointer, "canvas2d-first-window", 1, 80.0, 90.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&first, bounds, first_pointer, "canvas2d-first-window", 1, 80.0, 90.0, false, 0, SceneModifiers::default(), &mut input).unwrap());

    let actions = catalogue_actions(&mut input);
    let addressed = actions
        .iter()
        .map(|action| {
            let args = Value::from(action.args.as_ref().unwrap());
            (args["surfaceId"].as_str().unwrap().to_string(), action.action.clone(), args["cancelled"].as_bool().unwrap_or(false))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        addressed,
        [
            ("canvas2d-pointer-first".into(), "canvasPointerDown".into(), false),
            ("canvas2d-pointer-second".into(), "canvasPointerDown".into(), false),
            ("canvas2d-pointer-second".into(), "canvasPointerUp".into(), true),
            ("canvas2d-pointer-first".into(), "canvasPointerMove".into(), false),
            ("canvas2d-pointer-first".into(), "canvasPointerUp".into(), false),
        ]
    );
}

#[test]
fn scene_camera_deadlines_saturate_before_ownership_and_close_cursor_restores_one_per_step() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    clear_camera_fixture(camera_fixture_grant());
    SCENE_CAMERA_DISPATCH_FAULT.with(|cell| *cell.borrow_mut() = None);
    for index in 0..SCENE_CAMERA_DISPATCH_CAPACITY {
        schedule_scene_camera_dispatch(&format!("surface-{index}"), &format!("surface-{index}"));
    }
    schedule_scene_camera_dispatch("overflow", "overflow");
    let mut cursor = SceneCameraDispatchCursor::begin(app_now_ms(), camera_fixture_grant()).unwrap().0;
    assert!(matches!(cursor.step(camera_fixture_grant()).unwrap().0, SceneCameraDispatchStep::Fault("scene camera deadline credits exceeded")));
    for remaining in (0..SCENE_CAMERA_DISPATCH_CAPACITY).rev() {
        assert!(!matches!(cursor.close_step(camera_fixture_grant()).unwrap(), semio_framework_job::InteractiveJobCloseStep::Complete { .. }));
        assert_eq!(cursor.entries.len(), remaining);
    }
    assert!(matches!(cursor.close_step(camera_fixture_grant()).unwrap(), semio_framework_job::InteractiveJobCloseStep::Complete { .. }));
    assert!(cursor.terminal_is_empty());
    SCENE_CAMERA_DISPATCH_DEADLINES_MS.with(|cell| assert_eq!(cell.borrow().len(), SCENE_CAMERA_DISPATCH_CAPACITY));
    clear_camera_fixture(camera_fixture_grant());
}

#[test]
fn canvas_framing_waits_for_measurement_and_preserves_navigation() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let mut scene = canvas_scene("framing-window", "[]".into());
    scene.canvas_2d.as_mut().unwrap().framing = Some(semio_ui_scene_plane::Canvas2dFraming { revision: 1, bounds: [-100.0, -50.0, 300.0, 150.0], padding: 40.0 });
    assert!(!apply_canvas_framing(&scene, Rect::new(0.0, 0.0, 0.0, 0.0)));
    assert!(apply_canvas_framing(&scene, Rect::new(0.0, 0.0, 800.0, 600.0)));
    let fitted = scene_state(&scene.host_id).viewport;
    assert_eq!((fitted.x, fitted.y), (100.0, 50.0));
    assert!((fitted.zoom - 1.8).abs() < 1e-6);
    mutate_scene_state(&scene.host_id, |state| state.viewport.x = 777.0);
    assert!(!apply_canvas_framing(&scene, Rect::new(0.0, 0.0, 900.0, 700.0)));
    assert_eq!(scene_state(&scene.host_id).viewport.x, 777.0);
    scene.canvas_2d.as_mut().unwrap().framing.as_mut().unwrap().revision = 2;
    assert!(apply_canvas_framing(&scene, Rect::new(0.0, 0.0, 900.0, 700.0)));
    assert_eq!(scene_state(&scene.host_id).viewport.x, 100.0);
}

#[test]
fn canvas_render_frames_the_declared_bounds_once_even_when_text_framing_is_requested() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let mut scene = canvas_scene("text-framing-window", json!([{ "role": "meta", "textFraming": true }]).to_string());
    scene.canvas_2d.as_mut().unwrap().framing = Some(semio_ui_scene_plane::Canvas2dFraming { revision: 1, bounds: [-100.0, -50.0, 300.0, 150.0], padding: 40.0 });
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let (mut scroll, mut collapsed, mut selects) = (HashMap::new(), HashMap::new(), HashMap::new());
    let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
    let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
    render_canvas_2d(&scene, bounds, &mut ctx, None);
    assert_eq!((scene_state(&scene.host_id).viewport.x, scene_state(&scene.host_id).viewport.y), (100.0, 50.0));
    mutate_scene_state(&scene.host_id, |state| state.viewport.x = 777.0);
    render_canvas_2d(&scene, bounds, &mut ctx, None);
    assert_eq!(scene_state(&scene.host_id).viewport.x, 777.0);
}

//#region 🧭️Gumball
/// 🧭️ An armed Transform utility: the `meta:utility` and `meta:gumball` layers a plugin emits (pivot at the world origin).
fn gumball_scene(surface_id: &str, live: bool) -> UiComponentSceneNode {
    gumball_scene_with_bodies(surface_id, live, json!([]))
}

/// 🧱️ The same armed gumball with the selected bodies (layer-unit `[x, y, width, height]` rectangles) a press may grab.
fn gumball_scene_with_bodies(surface_id: &str, live: bool, bodies: Value) -> UiComponentSceneNode {
    let layers = json!([
        { "id": "meta:utility", "role": "meta", "utility": "transform" },
        { "id": "meta:gumball", "role": "meta", "gumball": { "active": true, "liveDispatch": live, "gestureActions": { "translate": "streamTranslateSelection", "rotate": "streamRotateSelection", "scale": "streamScaleSelection", "abort": "abortTransform" }, "pivotLayer": [0, 0], "bodies": bodies, "selectionIds": ["frame-1"], "config": { "moveAxes": true, "rotate": true, "scaleAxes": true, "scaleUniform": true } } }
    ]);
    let node = canvas_scene(surface_id, layers.to_string());
    mutate_scene_state(surface_id, |state| state.viewport = Viewport { x: 0.0, y: 0.0, zoom: 1.0 });
    node
}

fn gumball_actions(input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Vec<(String, Value)> {
    catalogue_actions(input).into_iter().map(|action| (action.action.clone(), Value::from(action.args.as_ref().expect("gumball args")))).collect()
}

/// 🧭️ The live seam: a press on the x knob (pivot at the canvas centre, knob 56 px right) opens the gumball gesture —
/// never a document pointer action — each move streams its cumulative offset from the press and the release commits the whole offset, every dispatch
/// addressed to the canvas surface; a press beside the handles and every body under the Transform utility reaches the document as a
/// plain click (`canvasPointerDown` / `canvasPointerUp`), so a frame is selected exactly as under Select.
#[test]
fn a_live_gumball_drag_streams_and_commits_through_the_canvas_seam() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = gumball_scene("canvas2d-gumball-live", true);
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let pointer = ui_render::PointerId(41);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 256.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 270.0, 150.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 280.0, 150.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    let actions = gumball_actions(&mut input);
    assert_eq!(actions.iter().map(|(action, args)| (action.as_str(), args["phase"].as_str(), args["dx"].as_f64(), args["surfaceId"].as_str())).collect::<Vec<_>>(), [
        ("streamTranslateSelection", Some("stream"), Some(14.0), Some("canvas2d-gumball-live")),
        ("translateSelection", Some("commit"), Some(24.0), Some("canvas2d-gumball-live")),
    ]);
    assert_eq!(actions[0].1["ids"], json!(["frame-1"]));
    assert_eq!(actions[0].1["windowId"], json!("canvas2d-gumball-window"));
    assert_eq!(actions[1].1["windowId"], json!("canvas2d-gumball-window"));
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(pointer).is_none()), "the gumball never opens a document pointer gesture");
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 205.0, 160.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 205.0, 160.0, false, 0, SceneModifiers::default(), &mut input).unwrap(), "the document gesture owns the release");
    assert_eq!(gumball_actions(&mut input).iter().map(|(action, _)| action.as_str()).collect::<Vec<_>>(), ["canvasPointerDown", "canvasPointerUp"], "a press beside the handles and bodies is a plain document click under the Transform utility, as in React");
}

/// 🧱️ The body grab: a press inside a selected body and on no handle opens a free move of the selection — never a document
/// pointer action — streaming and committing the offset of BOTH axes, as React's `moveBody` does; a press outside every body is a click.
/// ✊️ A first drag of an unselected Block handle or grip selects it and commits one movement.
#[test]
fn unselected_block_points_select_then_translate_without_panning() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    for (domain, id) in [("handle", "handle:a"), ("grip", "grip:a")] {
        let layers = json!([
            {"id":id,"kind":"circle","role":domain,"x":10.0,"y":-10.0,"width":20.0,"height":20.0},
            {"role":"meta","pickSelect":true,"pickDrag":"translateSelection","localDrag":"rectangle","pick":{"domainId":domain,"granularity":domain}}
        ]).to_string();
        let node = canvas_scene(&format!("first-drag-{domain}"), layers);
        mutate_scene_state(&node.host_id, |state| state.viewport = Viewport { x: 0.0, y: 0.0, zoom: 1.0 });
        let pointer = ui_render::PointerId(45);
        let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
        CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
        let (before, _) = canvas_state_snapshot(&node.host_id);
        assert!(canvas_pointer_button_into(&node, bounds, pointer, "first-drag-window", 1, 220.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
        assert!(canvas_pointer_move_into(&node, bounds, pointer, "first-drag-window", 1, 240.0, 160.0, SceneModifiers::default(), &mut input).unwrap());
        assert!(canvas_pointer_button_into(&node, bounds, pointer, "first-drag-window", 1, 260.0, 165.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
        let actions = gumball_actions(&mut input);
        assert_eq!(actions.iter().map(|(action, _)| action.as_str()).collect::<Vec<_>>(), ["interactionSelect", "translateSelection"]);
        assert_eq!(actions[1].1["ids"], json!([id]));
        assert_eq!(actions[1].1["dx"].as_f64(), Some(40.0));
        assert_eq!(actions[1].1["dy"].as_f64(), Some(15.0));
        let (after, _) = canvas_state_snapshot(&node.host_id);
        assert_eq!((after.x, after.y), (before.x, before.y));
        assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(pointer).is_none()));
    }
}

#[test]
fn a_live_body_drag_moves_the_selection_along_both_axes_through_the_canvas_seam() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = gumball_scene_with_bodies("canvas2d-gumball-body", true, json!([[-80, -40, 160, 80]]));
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let pointer = ui_render::PointerId(43);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 140.0, 125.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 170.0, 135.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 180.0, 140.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    let actions = gumball_actions(&mut input);
    assert_eq!(actions.iter().map(|(action, args)| (action.as_str(), args["phase"].as_str(), args["dx"].as_f64(), args["dy"].as_f64())).collect::<Vec<_>>(), [
        ("streamTranslateSelection", Some("stream"), Some(30.0), Some(10.0)),
        ("translateSelection", Some("commit"), Some(40.0), Some(15.0)),
    ]);
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(pointer).is_none()), "the body grab never opens a document pointer gesture");
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 20.0, 20.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-gumball-window", 1, 20.0, 20.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    assert_eq!(gumball_actions(&mut input).iter().map(|(action, _)| action.as_str()).collect::<Vec<_>>(), ["canvasPointerDown", "canvasPointerUp"], "a press outside every body is a document click");
}

/// 🧯️ A cancelled first drag leaves no translation; a click still selects, and empty drag pans.
#[test]
fn first_pick_drag_cancel_click_and_background_keep_their_own_lifecycles() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let layers = json!([
        {"id":"handle:a","kind":"circle","role":"handle","x":10.0,"y":-10.0,"width":20.0,"height":20.0},
        {"role":"meta","pickSelect":true,"pickDrag":"translateSelection","pick":{"domainId":"handle","granularity":"handle"}}
    ]).to_string();
    let node = canvas_scene("first-drag-cancel", layers);
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    mutate_scene_state(&node.host_id, |state| state.viewport = Viewport { x: 0.0, y: 0.0, zoom: 1.0 });
    let pointer = ui_render::PointerId(47);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "first-drag-cancel-window", 1, 220.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&node, bounds, pointer, "first-drag-cancel-window", 1, 240.0, 160.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(cancel_canvas_pointer_gesture_for(pointer, &mut input));
    assert_eq!(gumball_actions(&mut input).iter().map(|(action, _)| action.as_str()).collect::<Vec<_>>(), ["interactionSelect"]);
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(pointer).is_none()));
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "first-drag-cancel-window", 1, 220.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "first-drag-cancel-window", 1, 220.0, 150.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    assert_eq!(gumball_actions(&mut input).iter().map(|(action, _)| action.as_str()).collect::<Vec<_>>(), ["interactionSelect"]);
    let (before, _) = canvas_state_snapshot(&node.host_id);
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "first-drag-cancel-window", 1, 40.0, 40.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&node, bounds, pointer, "first-drag-cancel-window", 1, 70.0, 60.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&node, bounds, pointer, "first-drag-cancel-window", 1, 70.0, 60.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(gumball_actions(&mut input).is_empty());
    let (after, _) = canvas_state_snapshot(&node.host_id);
    assert_ne!((after.x, after.y), (before.x, before.y));
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().get(pointer).is_none()));
}

/// 👻️ A first-drag ghost is host-local and disappears on cancellation or commit.
#[test]
fn first_pick_drag_paints_only_while_active() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = canvas_scene("first-drag-ghost", json!([
        {"id":"handle:a","kind":"circle","role":"handle","x":10.0,"y":-10.0,"width":20.0,"height":20.0},
        {"role":"meta","pickSelect":true,"pickDrag":"translateSelection","pick":{"domainId":"handle","granularity":"handle"}}
    ]).to_string());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    mutate_scene_state(&node.host_id, |state| state.viewport = Viewport { x: 0.0, y: 0.0, zoom: 1.0 });
    let pointer = ui_render::PointerId(48);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    let painted = || {
        let mut draw = semio_ui_draw_contract::DrawList::default();
        semio_renderer_wgpu_canvas2d_host::paint(&node, bounds, (0.0, 0.0, 1.0), &semio_ui_theme::Theme::light(), &mut draw);
        draw.layers.iter().map(|layer| layer.ui_instances.len() + layer.vector_vertices.len()).sum::<usize>()
    };
    assert_eq!(painted(), 0);
    for commit in [false, true] {
        assert!(canvas_pointer_button_into(&node, bounds, pointer, "ghost-window", 1, 220.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
        assert!(canvas_pointer_move_into(&node, bounds, pointer, "ghost-window", 1, 240.0, 160.0, SceneModifiers::default(), &mut input).unwrap());
        assert!(painted() > 0);
        assert!(gumball_actions(&mut input).iter().all(|(action, _)| action != "translateSelection"));
        if commit { assert!(canvas_pointer_button_into(&node, bounds, pointer, "ghost-window", 1, 260.0, 165.0, false, 0, SceneModifiers::default(), &mut input).unwrap()); }
        else { assert!(cancel_canvas_pointer_gesture_for(pointer, &mut input)); }
        assert_eq!(painted(), 0);
        let actions = gumball_actions(&mut input);
        assert_eq!(actions.iter().filter(|(action, _)| action == "translateSelection").count(), usize::from(commit));
    }
}

/// 🧯️ A host cancel of a streamed gesture aborts it with zero trace; a non-live gesture dispatches only ONE one-shot pose
/// delta on release and nothing on cancel.
#[test]
fn gumball_cancels_abort_live_gestures_and_non_live_gestures_release_one_one_shot() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let pointer = ui_render::PointerId(42);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    let live = gumball_scene("canvas2d-gumball-cancel", true);
    assert!(canvas_pointer_button_into(&live, bounds, pointer, "canvas2d-gumball-cancel-window", 1, 256.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&live, bounds, pointer, "canvas2d-gumball-cancel-window", 1, 270.0, 150.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(cancel_canvas_pointer_gesture_for(pointer, &mut input));
    let actions = gumball_actions(&mut input);
    assert_eq!(actions.iter().map(|(action, args)| (action.as_str(), args["phase"].as_str(), args["reason"].as_str())).collect::<Vec<_>>(), [("streamTranslateSelection", Some("stream"), None), ("abortTransform", Some("abort"), Some("captureLost"))]);
    let one_shot = gumball_scene("canvas2d-gumball-one-shot", false);
    assert!(canvas_pointer_button_into(&one_shot, bounds, pointer, "canvas2d-gumball-one-shot-window", 1, 256.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&one_shot, bounds, pointer, "canvas2d-gumball-one-shot-window", 1, 270.0, 150.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(gumball_actions(&mut input).is_empty(), "a non-live gesture previews locally");
    assert!(canvas_pointer_button_into(&one_shot, bounds, pointer, "canvas2d-gumball-one-shot-window", 1, 290.0, 150.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    let actions = gumball_actions(&mut input);
    assert_eq!(actions.iter().map(|(action, args)| (action.as_str(), args.get("phase").is_none(), args["dx"].as_f64())).collect::<Vec<_>>(), [("translateSelection", true, Some(34.0))]);
    assert!(canvas_pointer_button_into(&one_shot, bounds, pointer, "canvas2d-gumball-one-shot-window", 1, 256.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&one_shot, bounds, pointer, "canvas2d-gumball-one-shot-window", 1, 300.0, 150.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(cancel_canvas_pointer_gesture_for(pointer, &mut input));
    assert!(gumball_actions(&mut input).is_empty(), "a cancelled non-live gesture leaves zero trace");
}

/// 🎨️ The armed gumball paints its handles over the canvas; any other utility paints none.
#[test]
fn the_armed_gumball_paints_and_any_other_utility_does_not() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let painted = |node: &UiComponentSceneNode| {
        let mut draw = semio_ui_draw_contract::DrawList::default();
        semio_renderer_wgpu_canvas2d_host::paint(node, bounds, (0.0, 0.0, 1.0), &semio_ui_theme::Theme::light(), &mut draw);
        draw.layers.iter().map(|layer| layer.ui_instances.len() + layer.vector_vertices.len()).sum::<usize>()
    };
    assert!(painted(&gumball_scene("canvas2d-gumball-paint", true)) > 0, "the armed gumball paints its handles");
    assert_eq!(painted(&canvas_scene("canvas2d-gumball-select", json!([{ "role": "meta", "utility": "select" }]).to_string())), 0);
}

#[test]
fn gumball_pivot_and_boundary_read_the_explicit_appearance_roles() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = gumball_scene("canvas2d-gumball-theme", true);
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    for theme in [semio_ui_theme::Theme::light(), semio_ui_theme::Theme::dark()] {
        let mut draw = semio_ui_draw_contract::DrawList::default();
        semio_renderer_wgpu_canvas2d_host::paint(&node, bounds, (0.0, 0.0, 1.0), &theme, &mut draw);
        let colors = draw.layers.iter().flat_map(|layer| layer.vector_vertices.iter().map(|vertex| vertex.color)).collect::<Vec<_>>();
        for role in [theme.text, theme.text_muted] {
            assert!(colors.contains(&[role.r, role.g, role.b, role.a]), "the explicit appearance role must reach the actual pivot paint");
        }
    }
}
//#endregion 🧭️Gumball

//#region 🖊️ScenePath
fn rect_segments(x: f64, y: f64, width: f64, height: f64) -> Value {
    json!([{ "kind": "move", "to": [x, y] }, { "kind": "line", "to": [x + width, y] }, { "kind": "line", "to": [x + width, y + height] }, { "kind": "line", "to": [x, y + height] }, { "kind": "close" }])
}

pub fn covers(triangle: &[semio_ui_draw_contract::VectorVertex], point: [f32; 2]) -> bool {
    let side = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0]);
    let (a, b, c) = (triangle[0].position, triangle[1].position, triangle[2].position);
    let (s1, s2, s3) = (side(a, b), side(b, c), side(c, a));
    (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)
}

/// 🖊️ Layout's Blueprint records as `ED/🖼️canvas` emits them (`segments` + solid fill + stroke, no `x`/`y`; a text run)
/// paint through the scene-node twin of `drawSceneNode`: the frame's fill triangles cover its screen centre, its stroke
/// colour reaches the vector paint, nothing falls back to the 8 px bounds box at the origin, the text run's glyphs land in
/// a later draw layer than the paper fill under them (record order across buckets) and every painted layer is clipped.
#[test]
fn layout_path_records_paint_their_geometry_in_record_order() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let paper = [0.97, 0.97, 0.98, 1.0];
    let fill = [0.85, 0.2, 0.1, 1.0];
    let stroke = [0.1, 0.45, 0.95, 1.0];
    let layers = json!([
        { "id": "layout.page-bg", "segments": rect_segments(0.0, 0.0, 200.0, 150.0), "fill": { "color": paper } },
        { "id": "frame-rect", "segments": rect_segments(20.0, 20.0, 100.0, 60.0), "fill": { "color": fill }, "stroke": { "color": stroke, "width": 2.5 } },
        { "id": "frame-text.text", "kind": "text", "x": 30.0, "y": 90.0, "width": 30.0, "height": 12.0, "text": { "content": "Hello", "size": 12.0, "fontFamily": "Anta" }, "fill": { "color": [0.0, 0.0, 0.0, 1.0] } }
    ]);
    let node = canvas_scene("canvas2d-scene-path", layers.to_string());
    mutate_scene_state("canvas2d-scene-path", |state| state.viewport = Viewport { x: 100.0, y: 75.0, zoom: 2.0 });
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let (mut scroll, mut collapsed, mut selects) = (HashMap::new(), HashMap::new(), HashMap::new());
    {
        let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
        render_canvas_2d(&node, Rect::new(0.0, 0.0, 400.0, 300.0), &mut ctx, None);
    }
    let triangles = |color: [f64; 4]| -> Vec<(usize, Vec<semio_ui_draw_contract::VectorVertex>)> {
        let color = color.map(|channel| channel as f32);
        draw.layers.iter().enumerate().flat_map(|(index, layer)| layer.vector_vertices.chunks(3).filter(move |triangle| triangle[0].color == color).map(move |triangle| (index, triangle.to_vec()))).collect()
    };
    assert!(triangles(fill).iter().any(|(_, triangle)| covers(triangle, [140.0, 100.0])), "the frame's fill covers its screen centre (world (70, 50) at zoom 2 about (100, 75))");
    assert!(!triangles(fill).iter().any(|(_, triangle)| covers(triangle, [30.0, 30.0])), "nothing of the frame paints outside it");
    assert!(!triangles(stroke).is_empty(), "the frame's stroke reaches the vector paint");
    let paper_layer = triangles(paper).iter().map(|(index, _)| *index).max().expect("the paper paints");
    let glyph_layer = draw.layers.iter().position(|layer| layer.ui_instances.iter().any(|instance| instance.params[2] == semio_ui_draw_contract::KIND_AFFINE_GLYPH)).expect("the text run paints affine glyphs");
    assert!(glyph_layer > paper_layer, "the text run's glyphs follow the paper in a later draw layer ({glyph_layer} > {paper_layer})");
    assert!(draw.layers.iter().filter(|layer| !layer.vector_vertices.is_empty() || !layer.ui_instances.is_empty()).all(|layer| layer.scissor.is_some()), "every painted layer sits under the canvas scissor");
}
//#endregion 🖊️ScenePath

/// 📌️ The shared React fixture: under a tight, a zoomed-in and a panned-out camera a `viewportAnchored` record paints exactly where
/// its coordinates name screen pixels, the glyphs React puts at `screen`.
#[test]
fn a_viewport_anchored_record_paints_at_the_same_screen_position_under_every_camera() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let fixture: Value = serde_json::from_str(include_str!("../../../📐️Canvas2dHost/🧪️tests/📌️viewport-anchored/🔣️.json")).unwrap();
    let number = |value: &Value| value.as_f64().unwrap() as f32;
    let [width, height] = [number(&fixture["viewport"][0]), number(&fixture["viewport"][1])];
    let paint = |surface: &str, anchored: bool, viewport: Viewport| {
        let mut layer = fixture["layer"].clone();
        layer["viewportAnchored"] = anchored.into();
        let node = canvas_scene(surface, json!([layer]).to_string());
        mutate_scene_state(surface, |state| state.viewport = viewport);
        let mut draw = semio_ui_draw_contract::DrawList::default();
        let mut atlas = semio_ui_text::FontAtlas::builtin();
        let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
        let theme = Theme::default();
        let (mut scroll, mut collapsed, mut selects) = (HashMap::new(), HashMap::new(), HashMap::new());
        {
            let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
            render_canvas_2d(&node, Rect::new(0.0, 0.0, width, height), &mut ctx, None);
        }
        let glyphs: Vec<String> = draw.layers.iter().flat_map(|layer| layer.ui_instances.iter()).filter(|instance| instance.params[2] == semio_ui_draw_contract::KIND_AFFINE_GLYPH).map(|instance| format!("{instance:?}")).collect();
        glyphs
    };
    let screen_pixels = paint("anchored-reference", false, Viewport { x: width / 2.0, y: height / 2.0, zoom: 1.0 });
    assert!(!screen_pixels.is_empty(), "the notice paints glyphs");
    for (index, camera) in fixture["cameras"].as_array().unwrap().iter().enumerate() {
        let [zoom, e, f] = [number(&camera["matrix"][0]), number(&camera["matrix"][4]), number(&camera["matrix"][5])];
        let viewport = Viewport { x: (width / 2.0 - e) / zoom, y: (height / 2.0 - f) / zoom, zoom };
        assert_eq!(paint(&format!("anchored-{index}"), true, viewport), screen_pixels, "{}", camera["name"]);
        assert_ne!(paint(&format!("moving-{index}"), false, viewport), screen_pixels, "{}", camera["name"]);
    }
}


#[test]
fn prepared_canvas_rasters_preserve_order_and_share_the_resident_key() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let fixture: Value = serde_json::from_str(include_str!("🔣️prepared-rasters.json")).unwrap();
    let ready: Vec<(&str, &str)> = fixture["ready"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap(), row[1].as_str().unwrap())).collect();
    let lookup = |asset: &str| ready.iter().find(|(id, _)| *id == asset).map(|(_, key)| *key);
    let layers: Vec<Value> = fixture["order"].as_array().unwrap().iter().enumerate().map(|(index, asset)| {
        json!({ "kind": "image", "id": index.to_string(), "image": { "assetId": asset, "width": 8, "height": 4 } })
    }).collect();
    let node = canvas_scene("prepared-raster-paint", json!(layers).to_string());
    let mut draw = semio_ui_draw_contract::DrawList::default();
    let mut atlas = semio_ui_text::FontAtlas::builtin();
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let (mut scroll, mut collapsed, mut selects) = (HashMap::new(), HashMap::new(), HashMap::new());
    let mut ctx = framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, 0.0);
    render_canvas_2d(&node, Rect::new(0.0, 0.0, 400.0, 300.0), &mut ctx, Some(&lookup));
    let painted: Vec<&str> = draw.layers.iter().flat_map(|layer| &layer.raster_instances).map(|(key, _)| key.as_str()).collect();
    let expected: Vec<&str> = fixture["painted"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
    assert_eq!(painted, expected);
}

#[test]
fn a_gesture_dragged_out_of_the_canvas_keeps_streaming_and_commits_on_release() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let scene = canvas_scene("capture-window", "[]".into());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let pointer = ui_render::PointerId(91);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());

    assert!(canvas_pointer_button_into(&scene, bounds, pointer, "capture-window", 1, 40.0, 50.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_move_into(&scene, bounds, pointer, "capture-window", 1, 450.0, 350.0, SceneModifiers::default(), &mut input).unwrap());
    assert!(canvas_pointer_button_into(&scene, bounds, pointer, "capture-window", 1, 460.0, 360.0, false, 0, SceneModifiers::default(), &mut input).unwrap());

    let actions = catalogue_actions(&mut input)
        .iter()
        .map(|action| {
            let args = Value::from(action.args.as_ref().unwrap());
            (action.action.clone(), args["cancelled"].as_bool().unwrap_or(false), args["x"].as_f64().unwrap())
        })
        .collect::<Vec<_>>();
    assert_eq!(actions, [("canvasPointerDown".into(), false, 40.0), ("canvasPointerMove".into(), false, 450.0), ("canvasPointerUp".into(), false, 460.0)]);
}

#[test]
fn canvas2d_reads_a_wheel_event_like_the_react_host() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎡️wheel-intent.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let number = |value: &serde_json::Value| value.as_f64().unwrap() as f32;
        let intent = semio_renderer_wgpu_scene_state::canvas_wheel_intent(number(&row["deltaX"]), number(&row["deltaY"]), row["command"].as_bool().unwrap(), row["shift"].as_bool().unwrap(), row["scrolling"].as_bool().unwrap());
        let expected = &row["expected"];
        let matches = match intent {
            semio_renderer_wgpu_scene_state::CanvasWheelIntent::Notch { delta_y } => expected["kind"] == "notch" && delta_y == number(&expected["deltaY"]),
            semio_renderer_wgpu_scene_state::CanvasWheelIntent::Pan { dx, dy } => expected["kind"] == "pan" && dx == number(&expected["dx"]) && dy == number(&expected["dy"]),
            semio_renderer_wgpu_scene_state::CanvasWheelIntent::Pinch { factor } => expected["kind"] == "pinch" && (factor - number(&expected["factor"])).abs() < 1e-4,
        };
        assert!(matches, "{}: {intent:?}", row["name"]);
    }
}

#[test]
fn canvas2d_two_fingers_cancel_the_stroke_and_move_the_camera_and_blur_ends_every_gesture() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let surface_id = "canvas2d-two-fingers";
    let node = canvas_scene(surface_id, json!([{ "role": "meta", "utility": "pencil" }]).to_string());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    mutate_scene_state(surface_id, |state| state.viewport = Viewport { x: 0.0, y: 0.0, zoom: 1.0 });
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    let window = "canvas2d-two-fingers-window";
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let names = |input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>| catalogue_actions(input).iter().map(|action| action.action.clone()).collect::<Vec<_>>();
    canvas_pointer_move_into(&node, bounds, ui_render::PointerId(1), window, 1, 100.0, 150.0, SceneModifiers::default(), &mut input).unwrap();
    assert_eq!(names(&mut input), ["canvasPointerMove"], "an armed utility hears the hover");
    canvas_pointer_button_into(&node, bounds, ui_render::PointerId(1), window, 1, 150.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap();
    canvas_pointer_button_into(&node, bounds, ui_render::PointerId(2), window, 1, 250.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap();
    assert_eq!(names(&mut input), ["canvasPointerDown", "canvasPointerUp"], "the second finger cancels the first one's gesture");
    canvas_pointer_move_into(&node, bounds, ui_render::PointerId(2), window, 1, 350.0, 150.0, SceneModifiers::default(), &mut input).unwrap();
    assert_eq!(scene_state(surface_id).viewport.zoom, 2.0);
    assert!(names(&mut input).is_empty(), "a pinch publishes no document action");
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());
    canvas_pointer_button_into(&node, bounds, ui_render::PointerId(1), window, 1, 150.0, 150.0, true, 0, SceneModifiers::default(), &mut input).unwrap();
    semio_renderer_wgpu_scene_state::request_all_canvas_pointer_gesture_cancels();
    while canvas_pointer_terminal_step(&mut input) {}
    assert_eq!(names(&mut input), ["canvasPointerDown", "canvasPointerUp"], "a blurred window releases the running gesture");
    assert!(CANVAS_GESTURE.with(|cell| cell.borrow().slots.iter().all(Option::is_none)));
}

#[test]
fn a_finger_right_after_the_pen_lifts_is_a_palm() {
    use semio_renderer_wgpu_scene_state::{canvas_palm_rejects, CANVAS_PALM_PEN_GRACE_MS};
    assert!(!canvas_palm_rejects(true, false, true, 1_000.0));
    assert!(!canvas_palm_rejects(true, false, false, 2_000.0));
    assert!(canvas_palm_rejects(false, true, true, 2_000.0 + CANVAS_PALM_PEN_GRACE_MS - 1.0));
    assert!(!canvas_palm_rejects(false, true, false, 2_100.0));
    assert!(!canvas_palm_rejects(false, false, true, 2_100.0));
    assert!(!canvas_palm_rejects(false, true, true, 2_000.0 + CANVAS_PALM_PEN_GRACE_MS));
}

#[test]
fn the_keyboard_cursor_matches_the_react_law() {
    use semio_renderer_wgpu_scene_render::{canvas_keyboard_meta, canvas_keyboard_step, CanvasKeyboardCursor, CanvasKeyboardKey, CanvasKeyboardPhase, CanvasKeyboardView};
    use semio_ui_wgpu_input::KeyAction;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/🔣️.json")).unwrap();
    let size = (fixture["size"][0].as_f64().unwrap(), fixture["size"][1].as_f64().unwrap());
    let key_of = |spec: &str| {
        let parts = spec.split('+').collect::<Vec<_>>();
        let key = match *parts.last().unwrap() {
            "ArrowLeft" => KeyAction::ArrowLeft,
            "ArrowRight" => KeyAction::ArrowRight,
            "ArrowUp" => KeyAction::ArrowUp,
            "ArrowDown" => KeyAction::ArrowDown,
            "Enter" => KeyAction::Enter,
            "Escape" => KeyAction::Escape,
            "Tab" => KeyAction::Tab,
            " " => KeyAction::Space(false),
            other => KeyAction::Char(other.to_string()),
        };
        CanvasKeyboardKey { key, shift: parts.contains(&"Shift"), alt: parts.contains(&"Alt"), repeat: parts.contains(&"Repeat") }
    };
    let meta_of = |declared: &serde_json::Value, drafting: bool, cycles: bool| {
        let mut cursor = serde_json::json!({ "mode": "click", "finish": "canvasCommitDraft" });
        cursor.as_object_mut().unwrap().extend(declared.as_object().unwrap().clone());
        canvas_keyboard_meta(&serde_json::json!({ "role": "meta", "gesture": drafting, "gestureCycle": cycles, "keyboardCursor": cursor })).unwrap()
    };
    let point = |row: &serde_json::Value| CanvasKeyboardCursor { x: row["x"].as_f64().unwrap(), y: row["y"].as_f64().unwrap(), down: row["down"].as_bool().unwrap(), ..Default::default() };
    let close = |left: f64, right: f64| (left - right).abs() < 1e-6;
    let mut carried = None;
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut view = CanvasKeyboardView { camera: (case["camera"]["x"].as_f64().unwrap(), case["camera"]["y"].as_f64().unwrap()), zoom: case["camera"]["zoom"].as_f64().unwrap(), size };
        let mut cursor = if case["continues"] == true { carried.take() } else { case["start"].is_object().then(|| point(&case["start"])) };
        let mut finished = None;
        let mut calls = Vec::new();
        let keys = case["keys"].as_array().unwrap().iter().flat_map(|spec| {
            let (name, times) = spec.as_str().unwrap().split_once('*').unwrap_or((spec.as_str().unwrap(), "1"));
            std::iter::repeat_n(key_of(name), times.parse().unwrap())
        });
        for (index, key) in keys.enumerate() {
            let mut declared = case["meta"].clone();
            let retarget = &case["retarget"][index.to_string()];
            if retarget.is_array() {
                declared["targets"] = retarget.clone();
            }
            let drafting = case["gestureFrom"].as_u64().is_some_and(|from| index as u64 >= from);
            let step = canvas_keyboard_step(&meta_of(&declared, drafting, false), cursor.as_ref(), &key, &view).expect("handled key");
            cursor = step.cursor;
            finished = step.finish.or(finished);
            view.camera = step.camera.unwrap_or(view.camera);
            calls.extend(step.calls);
        }
        let expected = case["cursor"].is_object().then(|| point(&case["cursor"]));
        assert_eq!(cursor.is_some(), expected.is_some(), "{name}");
        if let (Some(made), Some(expected)) = (&cursor, &expected) {
            assert!(close(made.x, expected.x) && close(made.y, expected.y) && made.down == expected.down, "{name}: {made:?}");
        }
        assert_eq!(calls.len(), case["calls"].as_array().unwrap().len(), "{name}: {calls:?}");
        for (made, expected) in calls.iter().zip(case["calls"].as_array().unwrap()) {
            let phase = match expected[0].as_str().unwrap() { "down" => CanvasKeyboardPhase::Down, "up" => CanvasKeyboardPhase::Up, _ => CanvasKeyboardPhase::Move };
            assert!(made.0 == phase && close(made.1, expected[1].as_f64().unwrap()) && close(made.2, expected[2].as_f64().unwrap()) && made.3 == expected[3].as_bool().unwrap(), "{name}: {made:?} {expected}");
        }
        assert_eq!(finished.as_deref(), case["finish"].as_str(), "{name}");
        assert!(close(view.camera.0, case["cameraAfter"][0].as_f64().unwrap()) && close(view.camera.1, case["cameraAfter"][1].as_f64().unwrap()), "{name}: {:?}", view.camera);
        carried = cursor;
    }
    for row in fixture["ignored"].as_array().unwrap() {
        let meta = meta_of(&row["meta"], row["drafting"] == true, row["cycles"] == true);
        let state = (row["shown"] == true).then(CanvasKeyboardCursor::default);
        let view = CanvasKeyboardView { camera: (0.0, 0.0), zoom: 100.0, size };
        assert_eq!(canvas_keyboard_step(&meta, state.as_ref(), &key_of(row["key"].as_str().unwrap()), &view), None, "{}", row["name"]);
    }
}

#[test]
fn a_long_press_cancels_the_running_gesture_once_and_its_release_is_no_click() {
    let _camera_owner = camera_fixture_lease(camera_fixture_grant());
    let node = canvas_scene("canvas2d-long-press", "[]".to_string());
    let bounds = Rect::new(0.0, 0.0, 400.0, 300.0);
    let pointer = ui_render::PointerId(31);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    CANVAS_GESTURE.with(|cell| *cell.borrow_mut() = CanvasGestureSlots::default());

    assert!(canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-long-press-window", 1, 40.0, 50.0, true, 0, SceneModifiers::default(), &mut input).unwrap());
    semio_renderer_wgpu_scene_state::request_all_canvas_pointer_gesture_cancels();
    assert!(canvas_pointer_terminal_step(&mut input));
    assert!(!canvas_pointer_terminal_step(&mut input), "the gesture is cancelled exactly once");
    let actions = catalogue_actions(&mut input);
    assert_eq!(actions.iter().map(|action| action.action.as_str()).collect::<Vec<_>>(), ["canvasPointerDown", "canvasPointerUp"]);
    assert_eq!(Value::from(actions[1].args.as_ref().unwrap())["cancelled"], true);
    assert!(!canvas_pointer_button_into(&node, bounds, pointer, "canvas2d-long-press-window", 1, 40.0, 50.0, false, 0, SceneModifiers::default(), &mut input).unwrap());
    assert!(catalogue_actions(&mut input).is_empty(), "lifting the finger neither releases nor clicks");
}
