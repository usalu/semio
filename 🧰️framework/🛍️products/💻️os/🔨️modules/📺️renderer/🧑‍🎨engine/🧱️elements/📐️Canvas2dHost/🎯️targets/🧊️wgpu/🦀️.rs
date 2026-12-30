//! 🧭️ wgpu twin of `📐️Canvas2dHost/🧭️gumball/🟦️.tsx`: the Canvas2d transform gumball a plugin arms with its
//! `meta:gumball` layer (`📐️Canvas2dHost/🧬️schema/🔣️gumball-meta`). The handle geometry, the press hit test and the
//! gesture algebra are the overlay's, replayed over the shared corpus `📐️Canvas2dHost/🧫️fixtures/🧫️gumball-dispatch`: a
//! live gumball streams its gesture (`phase` stream/commit/abort) into the app's ONE open tool transaction, a non-live
//! one previews a local ghost and dispatches ONE one-shot pose delta on release (ticket
//! `26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING`, design §5, decision 2026-09-30 21:36). `🎞️Scenes` routes its Canvas2d
//! pointer, cancel and paint seams through [`pointer_button_into`], [`pointer_move_into`], [`cancel_into`] and [`paint`].

use serde::Deserialize;
use serde_json::{json, Value};
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_theme::Rgba;
use semio_ui_declaration::ui::UiComponentSceneNode;
use semio_renderer_wgpu_scene_state::{GUMBALL, GumballConfig, GumballGesture, GumballGestureActions, GumballHandle, GumballMotion, GumballSlot, GumballView, ModelToLayer, pivot_screen, total};

//#region 📐️Geometry
/// 📏️ Screen pixels from the pivot to the move knobs; the scale knobs sit at three quarters of it on the diagonals.
pub(crate) const HANDLE_LENGTH: f64 = 56.0;
/// ⭕️ Screen radius of the turn ring; the uniform-scale knob sits on it at 0.7 of the radius per axis.
pub(crate) const ROTATE_RADIUS: f64 = 44.0;
/// 🎯️ Screen radius a knob is pressed within.
pub(crate) const HIT_RADIUS: f64 = 10.0;
/// 💍️ Screen half-width of the turn ring's press band.
pub(crate) const RING_HIT_BAND: f64 = 4.0;

const IDENTITY_MAP: ModelToLayer = ModelToLayer { scale: [1.0, 1.0], offset: [0.0, 0.0] };

/// 🧿️ The `gumball` record of a `meta:gumball` layer.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GumballMeta {
    pub active: bool,
    #[serde(default)]
    pub live_dispatch: bool,
    #[serde(default)]
    pub gesture_actions: Option<GumballGestureActions>,
    pub pivot_layer: [f64; 2],
    #[serde(default)]
    pub model_to_layer: Option<ModelToLayer>,
    #[serde(default)]
    pub bodies: Vec<[f64; 4]>,
    pub selection_ids: Vec<String>,
    pub config: GumballConfig,
}

#[derive(Deserialize)]
struct MetaLayer {
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    gumball: Option<GumballMeta>,
}

/// 🧩️ The active `meta:gumball` layer of a scene's `layersJson`.
pub(crate) fn parse_meta(layers_json: &str) -> Option<GumballMeta> {
    let layers: Vec<MetaLayer> = serde_json::from_str(layers_json).ok()?;
    layers.into_iter().filter(|layer| layer.role.as_deref() == Some("meta")).find_map(|layer| layer.gumball.filter(|gumball| gumball.active))
}

/// 🧩️ [`parse_meta`] of a published canvas, from its meta records alone.
fn gumball_meta(canvas: &ui_scene::Canvas2dScene) -> Option<GumballMeta> {
    semio_renderer_wgpu_scene_state::canvas_meta_layers(canvas).into_iter().filter_map(|layer| serde_json::from_value::<MetaLayer>(layer).ok()).find_map(|layer| layer.gumball.filter(|gumball| gumball.active))
}

/// 🔘️ Every knob's screen centre about `pivot`, topmost first — the order a press resolves them in.
pub(crate) fn knobs(pivot: (f64, f64)) -> [(GumballHandle, f64, f64); 5] {
    let diagonal = HANDLE_LENGTH * 0.75;
    let uniform = ROTATE_RADIUS * 0.7;
    [
        (GumballHandle::ScaleUniform, pivot.0 + uniform, pivot.1 - uniform),
        (GumballHandle::ScaleY, pivot.0 - diagonal, pivot.1 + diagonal),
        (GumballHandle::ScaleX, pivot.0 + diagonal, pivot.1 + diagonal),
        (GumballHandle::MoveY, pivot.0, pivot.1 - HANDLE_LENGTH),
        (GumballHandle::MoveX, pivot.0 + HANDLE_LENGTH, pivot.1),
    ]
}

/// 🧱️ Whether local `(x, y)` lies inside one of the selected bodies under `view`.
fn body_at(meta: &GumballMeta, view: &GumballView, x: f64, y: f64) -> bool {
    meta.bodies.iter().any(|[left, top, width, height]| {
        let (from_x, from_y) = pivot_screen([*left, *top], view);
        let (to_x, to_y) = pivot_screen([left + width, top + height], view);
        x >= from_x && x <= to_x && y >= from_y && y <= to_y
    })
}

/// 👆️ The handle a press at local `(x, y)` grabs: the topmost enabled knob within its hit radius, else the turn ring
/// within its band, else a selected body.
pub(crate) fn handle_at(meta: &GumballMeta, view: &GumballView, x: f64, y: f64) -> Option<GumballHandle> {
    if !meta.active {
        return None;
    }
    let pivot = pivot_screen(meta.pivot_layer, view);
    knobs(pivot)
        .into_iter()
        .find(|(kind, knob_x, knob_y)| kind.enabled(&meta.config) && (x - knob_x).hypot(y - knob_y) <= HIT_RADIUS)
        .map(|(kind, _, _)| kind)
        .or_else(|| (meta.config.rotate && ((x - pivot.0).hypot(y - pivot.1) - ROTATE_RADIUS).abs() <= RING_HIT_BAND).then_some(GumballHandle::Rotate))
        .or_else(|| (GumballHandle::MoveBody.enabled(&meta.config) && body_at(meta, view, x, y)).then_some(GumballHandle::MoveBody))
}
//#endregion 📐️Geometry

/// 🚦️ Where a dispatch sits in a streamed gesture; absent = a one-shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GumballPhase {
    Stream,
    Commit,
    Abort(&'static str),
}

/// 📤️ One gumball dispatch: the verb, the pinned ids, the pose delta (absent for an abort) and the phase.
#[derive(Clone, Debug, PartialEq)]
pub struct GumballDispatch {
    pub verb: String,
    pub ids: Vec<String>,
    pub motion: Option<GumballMotion>,
    pub phase: Option<GumballPhase>,
}

impl GumballDispatch {
    /// 🧾️ The dispatch's action args, exactly as `🧭️gumball/🟦️.tsx` sends them.
    pub(crate) fn args(&self) -> Value {
        let mut args = serde_json::Map::new();
        args.insert("ids".into(), json!(self.ids));
        match self.motion {
            Some(GumballMotion::Translate { dx, dy }) => {
                args.insert("dx".into(), json!(dx));
                args.insert("dy".into(), json!(dy));
                args.insert("dz".into(), json!(0));
            }
            Some(GumballMotion::Rotate { angle }) => {
                args.insert("ax".into(), json!(0));
                args.insert("ay".into(), json!(0));
                args.insert("az".into(), json!(1));
                args.insert("angle".into(), json!(angle));
            }
            Some(GumballMotion::Scale { sx, sy }) => {
                args.insert("sx".into(), json!(sx));
                args.insert("sy".into(), json!(sy));
                args.insert("sz".into(), json!(1));
            }
            None => {}
        }
        match self.phase {
            Some(GumballPhase::Stream) => {
                args.insert("phase".into(), json!("stream"));
            }
            Some(GumballPhase::Commit) => {
                args.insert("phase".into(), json!("commit"));
            }
            Some(GumballPhase::Abort(reason)) => {
                args.insert("phase".into(), json!("abort"));
                args.insert("reason".into(), json!(reason));
            }
            None => {}
        }
        Value::Object(args)
    }
}

/// ✊️ The gesture a press of `kind` at local `(x, y)` opens.
pub fn begin(meta: &GumballMeta, kind: GumballHandle, x: f64, y: f64) -> GumballGesture {
    GumballGesture { kind, start: (x, y), pivot_layer: meta.pivot_layer, model_to_layer: meta.model_to_layer.unwrap_or(IDENTITY_MAP), ids: meta.selection_ids.clone(), live: meta.live_dispatch, gesture_actions: meta.gesture_actions.clone(), total: None, streamed: false }
}

pub fn identity(kind: GumballHandle) -> GumballMotion {
    match kind {
        GumballHandle::MoveBody | GumballHandle::MoveX | GumballHandle::MoveY => GumballMotion::Translate { dx: 0.0, dy: 0.0 },
        GumballHandle::Rotate => GumballMotion::Rotate { angle: 0.0 },
        GumballHandle::ScaleX | GumballHandle::ScaleY | GumballHandle::ScaleUniform => GumballMotion::Scale { sx: 1.0, sy: 1.0 },
    }
}

pub fn dispatch(gesture: &GumballGesture, motion: Option<GumballMotion>, phase: Option<GumballPhase>) -> GumballDispatch {
    GumballDispatch { verb: match (&gesture.gesture_actions, phase) {
        (Some(actions), Some(GumballPhase::Stream)) => match gesture.kind.verb() { "translateSelection" => &actions.translate, "rotateSelection" => &actions.rotate, _ => &actions.scale }.clone(),
        (Some(actions), Some(GumballPhase::Abort(_))) => actions.abort.clone(),
        _ => gesture.kind.verb().into(),
    }, ids: gesture.ids.clone(), motion, phase }
}

/// 🌊️ A pointer move: a live gesture streams its CUMULATIVE pose delta from the press — every tick is idempotent, so a
/// tick the app drops as stale costs the gesture nothing — and the identity while the pointer is back on the press point
/// once a tick went out; a non-live one records its total for the ghost.
pub fn drag(gesture: &mut GumballGesture, view: &GumballView, x: f64, y: f64) -> Option<GumballDispatch> {
    let current = total(gesture, view, x, y);
    if !gesture.live {
        gesture.total = current.or(gesture.total);
        return None;
    }
    if current == gesture.total {
        return None;
    }
    gesture.total = current;
    gesture.streamed = true;
    Some(dispatch(gesture, Some(current.unwrap_or_else(|| identity(gesture.kind))), Some(GumballPhase::Stream)))
}

/// 💾️ The release at local `(x, y)`: a live gesture commits its ONE transaction with the whole cumulative pose delta (the
/// identity when the pointer is back on the press point; nothing when it never moved); a non-live one dispatches its whole
/// pose delta as ONE one-shot.
pub fn release(gesture: &GumballGesture, view: &GumballView, x: f64, y: f64) -> Option<GumballDispatch> {
    let current = total(gesture, view, x, y);
    if !gesture.live {
        return current.map(|motion| dispatch(gesture, Some(motion), None));
    }
    if !gesture.streamed && gesture.gesture_actions.is_some() { return current.map(|motion| dispatch(gesture, Some(motion), None)); }
    if !gesture.streamed && current.is_none() { return None; }
    Some(dispatch(gesture, Some(current.unwrap_or_else(|| identity(gesture.kind))), Some(GumballPhase::Commit)))
}

/// 🧯️ A host cancel: a live gesture that streamed drops its open transaction with zero trace; anything else sends nothing.
pub fn cancel(gesture: &GumballGesture, reason: &'static str) -> Option<GumballDispatch> {
    (gesture.live && gesture.streamed).then(|| dispatch(gesture, None, Some(GumballPhase::Abort(reason))))
}
//#endregion 🧮️Algebra

fn view_of(inner: Rect, camera: (f64, f64, f64)) -> GumballView {
    GumballView { camera_x: camera.0, camera_y: camera.1, zoom: camera.2, width: f64::from(inner.w), height: f64::from(inner.h) }
}

pub fn local(inner: Rect, x: f32, y: f32) -> (f64, f64) {
    (f64::from(x - inner.x), f64::from(y - inner.y))
}

/// 🟢️ Whether the scene's Transform utility is armed — React shows the overlay under exactly this utility.
pub fn armed(scene: &UiComponentSceneNode) -> bool {
    semio_renderer_wgpu_scene_state::canvas_active_utility(scene).as_deref() == Some("transform")
}

pub fn publish(slot: &GumballSlot, dispatch: Option<GumballDispatch>, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>, commit: impl FnOnce()) -> Result<(), semio_ui_action::BoundedActionFault> {
    let Some(dispatch) = dispatch else {
        commit();
        return Ok(());
    };
    let mut args = dispatch.args();
    if let Value::Object(entries) = &mut args {
        entries.insert("surfaceId".into(), json!(slot.surface_id));
        entries.insert("windowId".into(), json!(slot.window_id));
    }
    let action = ActionDescriptor { controller_id: slot.controller_id.clone(), action: dispatch.verb.into(), args: Some(semio_framework::DslValue::from(&args)) };
    semio_renderer_wgpu_scene_state::write_scene_action_batch(input, &[action], commit)
}

fn clear_slot() {
    GUMBALL.with(|cell| {
        cell.borrow_mut().take();
    });
}

fn owns(slot: &GumballSlot, pointer_id: ui_render::PointerId, window_id: &str, host_id: &str, document_generation: u64) -> bool {
    slot.pointer_id == pointer_id && slot.window_id == window_id && slot.host_id == host_id && slot.document_generation == document_generation
}

/// 🖱️ The Canvas2d pointer button seam: under the Transform utility a primary press grabs the handle or selected body it
/// hits (a press on a miss reaches the canvas, which selects as under Select) and the release ends the gesture it owns. `None` leaves
/// the event to the canvas's own gestures (middle-button pan, other utilities).
#[allow(clippy::too_many_arguments)]
pub fn pointer_button_into(
    scene: &UiComponentSceneNode,
    inner: Rect,
    pointer_id: ui_render::PointerId,
    window_id: &str,
    document_generation: u64,
    x: f32,
    y: f32,
    down: bool,
    button: i16,
    camera: (f64, f64, f64),
    input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>,
) -> Result<Option<bool>, semio_ui_action::BoundedActionFault> {
    if !down {
        let Some(slot) = GUMBALL.with(|cell| cell.borrow().clone().filter(|slot| owns(slot, pointer_id, window_id, &scene.host_id, document_generation))) else { return Ok(None) };
        let (local_x, local_y) = local(inner, x, y);
        publish(&slot, release(&slot.gesture, &slot.view, local_x, local_y), input, clear_slot)?;
        return Ok(Some(true));
    }
    if button != 0 || !armed(scene) {
        return Ok(None);
    }
    let view = view_of(inner, camera);
    let (local_x, local_y) = local(inner, x, y);
    let Some(meta) = scene.canvas_2d.as_ref().and_then(gumball_meta) else { return Ok(None) };
    let Some(kind) = handle_at(&meta, &view, local_x, local_y) else { return Ok(None) };
    if GUMBALL.with(|cell| cell.borrow().is_some()) {
        cancel_into(None, "captureLost", input)?;
    }
    let slot = GumballSlot {
        pointer_id,
        window_id: window_id.to_string(),
        host_id: scene.host_id.clone(),
        document_generation,
        controller_id: scene.controller_id.clone(),
        surface_id: scene.surface_id.clone(),
        view,
        gesture: begin(&meta, kind, local_x, local_y),
        pointer: (local_x, local_y),
        cancellation_requested: false,
    };
    GUMBALL.with(|cell| *cell.borrow_mut() = Some(slot));
    Ok(Some(true))
}

/// 🐾️ The Canvas2d pointer move seam: the gesture this pointer owns follows it anywhere (pointer capture), streaming a
/// live tick or moving the local ghost. `None` when the pointer owns no gumball gesture.
#[allow(clippy::too_many_arguments)]
pub fn pointer_move_into(
    scene: &UiComponentSceneNode,
    inner: Rect,
    pointer_id: ui_render::PointerId,
    window_id: &str,
    document_generation: u64,
    x: f32,
    y: f32,
    camera: (f64, f64, f64),
    input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>,
) -> Result<Option<bool>, semio_ui_action::BoundedActionFault> {
    let Some(mut slot) = GUMBALL.with(|cell| cell.borrow().clone().filter(|slot| owns(slot, pointer_id, window_id, &scene.host_id, document_generation))) else { return Ok(None) };
    slot.view = view_of(inner, camera);
    slot.pointer = local(inner, x, y);
    let step = drag(&mut slot.gesture, &slot.view, slot.pointer.0, slot.pointer.1);
    let next = slot.clone();
    publish(&slot, step, input, move || GUMBALL.with(|cell| *cell.borrow_mut() = Some(next)))?;
    Ok(Some(true))
}

/// 🛑️ Cancels the gumball gesture `pointer_id` owns (any, when `None`): a live gesture that streamed sends its abort with
/// `reason`; the slot clears either way. `true` when a gesture was cancelled.
pub fn cancel_into(pointer_id: Option<ui_render::PointerId>, reason: &'static str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(slot) = GUMBALL.with(|cell| cell.borrow().clone().filter(|slot| pointer_id.is_none_or(|pointer_id| slot.pointer_id == pointer_id))) else { return Ok(false) };
    if crate::element_contracts::ui_document_close_pending_for(&slot.window_id) || semio_renderer_wgpu_scene_state::scene_host_retiring(&slot.host_id) {
        clear_slot();
        return Ok(true);
    }
    publish(&slot, cancel(&slot.gesture, reason), input, clear_slot)?;
    Ok(true)
}

/// 🥀️ Cancels a gesture of `window_id`/`host_id` opened on another document generation than the live one.
pub fn cancel_stale_into(window_id: &str, host_id: &str, document_generation: u64, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    let stale = GUMBALL.with(|cell| cell.borrow().as_ref().filter(|slot| slot.window_id == window_id && slot.host_id == host_id && slot.document_generation != document_generation).map(|slot| slot.pointer_id));
    if let Some(pointer_id) = stale {
        cancel_into(Some(pointer_id), "captureLost", input)?;
    }
    Ok(())
}

/// ⏰️ The pointer whose gesture a terminal step must cancel now.
pub fn cancel_due() -> Option<ui_render::PointerId> {
    GUMBALL.with(|cell| cell.borrow().as_ref().filter(|slot| slot.cancellation_requested).map(|slot| slot.pointer_id))
}

/// 🧹️ Drops the gesture of a window entering close (the app's `retiring` host event aborts its transaction).
pub fn retire_window(window_id: &str) -> bool {
    GUMBALL.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_some_and(|slot| slot.window_id == window_id) {
            *slot = None;
            return true;
        }
        false
    })
}
//#endregion 🖱️Input

//#region 🎨️Paint
const CIRCLE_SEGMENTS: usize = 32;
const RING_DASHES: usize = 36;

fn circle_points(cx: f32, cy: f32, radius: f32, segments: usize) -> Vec<[f32; 2]> {
    (0..segments).map(|index| index as f32 / segments as f32 * std::f32::consts::TAU).map(|angle| [cx + radius * angle.cos(), cy + radius * angle.sin()]).collect()
}

fn disc(draw: &mut semio_ui_draw_contract::DrawList, cx: f32, cy: f32, radius: f32, color: Rgba) {
    draw.push_triangle_fan(&circle_points(cx, cy, radius, CIRCLE_SEGMENTS), color);
}

pub fn ring(draw: &mut semio_ui_draw_contract::DrawList, cx: f32, cy: f32, radius: f32, color: Rgba, width: f32, dashed: bool) {
    let points = circle_points(cx, cy, radius, if dashed { RING_DASHES * 2 } else { CIRCLE_SEGMENTS });
    for index in (0..points.len()).step_by(if dashed { 2 } else { 1 }) {
        let (a, b) = (points[index], points[(index + 1) % points.len()]);
        draw.push_line(a[0], a[1], b[0], b[1], color, width);
    }
}

/// 🎨️ Paints the armed gumball of `scene` over its canvas `inner` under `camera` — the handles of
/// `🧭️gumball/🟦️.tsx`, the press marker while a gesture is open and the ghost of a non-live gesture.
#[derive(Debug, PartialEq)]
pub(crate) struct CanvasPickGhost { pub from: [f32; 2], pub to: [f32; 2], pub radius: f32 }

/// 👻️ Projects the circles owned by the picked IDs with the current canvas camera.
pub(crate) fn pick_drag_ghosts(layers: &[Value], drag: &semio_renderer_wgpu_scene_state::CanvasPickDrag, bounds: Rect, camera: (f64, f64, f64)) -> Vec<CanvasPickGhost> {
    let (cx, cy, zoom) = camera;
    if bounds.w <= 0.0 || bounds.h <= 0.0 || !bounds.w.is_finite() || !bounds.h.is_finite() || !bounds.x.is_finite() || !bounds.y.is_finite() { return Vec::new(); }
    if !cx.is_finite() || !cy.is_finite() || !zoom.is_finite() || zoom <= 0.0 { return Vec::new(); }
    let screen = |x: f64, y: f64| [f64::from(bounds.x) + f64::from(bounds.w) / 2.0 + (x - cx) * zoom, f64::from(bounds.y) + f64::from(bounds.h) / 2.0 + (y - cy) * zoom];
    let press = screen(f64::from(drag.from_x), f64::from(drag.from_y));
    let delta = [f64::from(drag.pointer_x) - press[0], f64::from(drag.pointer_y) - press[1]];
    if !delta.iter().all(|value| value.is_finite()) { return Vec::new(); }
    layers.iter().filter_map(|layer| {
        if layer.get("kind").and_then(Value::as_str) != Some("circle") { return None; }
        let id = layer.get("id").and_then(Value::as_str)?;
        let target = layer.get("pickId").and_then(Value::as_str).unwrap_or(id);
        if !drag.ids.iter().any(|id| id == target) { return None; }
        let x = layer.get("x")?.as_f64()?;
        let y = layer.get("y")?.as_f64()?;
        let width = layer.get("width").and_then(Value::as_f64).unwrap_or(0.0);
        let height = layer.get("height").and_then(Value::as_f64).unwrap_or(0.0);
        let point = screen(x + width / 2.0, y + height / 2.0);
        let radius = width.max(height).max(0.0) * zoom / 2.0;
        let to = [point[0] + delta[0], point[1] + delta[1]];
        if !point.iter().chain(to.iter()).chain([&radius]).all(|value| value.is_finite() && value.abs() <= f32::MAX as f64) { return None; }
        Some(CanvasPickGhost { from: [point[0] as f32, point[1] as f32], to: [to[0] as f32, to[1] as f32], radius: radius as f32 })
    }).take(1024).collect()
}

fn paint_pick_drag(scene: &UiComponentSceneNode, inner: Rect, camera: (f64, f64, f64), theme: &semio_ui_theme::Theme, draw: &mut semio_ui_draw_contract::DrawList) {
    let Some(canvas) = scene.canvas_2d.as_ref() else { return };
    semio_renderer_wgpu_scene_state::CANVAS_GESTURE.with(|cell| {
        let gestures = cell.borrow();
        let Some(drag) = gestures.slots.iter().flatten().find(|gesture| gesture.host_id == scene.host_id && gesture.pick_drag.is_some()).and_then(|gesture| gesture.pick_drag.as_ref()) else { return };
        let layers = semio_renderer_wgpu_scene_state::canvas_layers::<Value>(canvas);
        let color = theme.warning.with_alpha(0.9);
        for ghost in pick_drag_ghosts(&layers, drag, inner, camera) {
            let [x, y] = ghost.from;
            let [end_x, end_y] = ghost.to;
            let length = (end_x - x).hypot(end_y - y);
            if length.is_finite() && length > 0.0 {
                let mut at = 0.0;
                for _ in 0..256 {
                    if at >= length { break; }
                    let to = (at + 6.0_f32).min(length);
                    draw.push_line(x + (end_x - x) * at / length, y + (end_y - y) * at / length, x + (end_x - x) * to / length, y + (end_y - y) * to / length, color, 1.5);
                    at += 10.0;
                }
            }
            ring(draw, end_x, end_y, ghost.radius, color, 2.0, false);
        }
    });
}

pub fn paint(scene: &UiComponentSceneNode, inner: Rect, camera: (f64, f64, f64), theme: &semio_ui_theme::Theme, draw: &mut semio_ui_draw_contract::DrawList) {
    paint_pick_drag(scene, inner, camera, theme, draw);
    if !armed(scene) || inner.w <= 0.0 || inner.h <= 0.0 {
        return;
    }
    let Some(meta) = scene.canvas_2d.as_ref().and_then(gumball_meta) else { return };
    let view = view_of(inner, camera);
    let (px, py) = pivot_screen(meta.pivot_layer, &view);
    let (cx, cy) = (inner.x + px as f32, inner.y + py as f32);
    let axis = |index: u8, alpha: f32| semio_ui_draw_contract::gizmo::spatial_axis_rgba(index, alpha);
    let knob = |kind: GumballHandle| knobs((px, py)).into_iter().find(|(candidate, _, _)| *candidate == kind).map_or((cx, cy), |(_, x, y)| (inner.x + x as f32, inner.y + y as f32));
    let radius = HIT_RADIUS as f32;
    if meta.config.rotate {
        ring(draw, cx, cy, ROTATE_RADIUS as f32, axis(1, 1.0), 1.5, true);
    }
    if meta.config.move_axes {
        for (kind, index) in [(GumballHandle::MoveX, 0), (GumballHandle::MoveY, 1)] {
            let (x, y) = knob(kind);
            draw.push_line(cx, cy, x, y, axis(index, 1.0), 2.0);
            disc(draw, x, y, radius, axis(index, 1.0));
        }
    }
    if meta.config.scale_axes {
        for (kind, index) in [(GumballHandle::ScaleX, 0), (GumballHandle::ScaleY, 1)] {
            let (x, y) = knob(kind);
            disc(draw, x, y, radius, axis(index, 0.85));
        }
    }
    if meta.config.scale_uniform {
        let (x, y) = knob(GumballHandle::ScaleUniform);
        disc(draw, x, y, radius, axis(2, 1.0));
    }
    disc(draw, cx, cy, 4.0, theme.text);
    ring(draw, cx, cy, 4.0, theme.text_muted, 1.0, false);
    let Some(slot) = GUMBALL.with(|cell| cell.borrow().clone().filter(|slot| slot.host_id == scene.host_id)) else { return };
    let marker = theme.warning.with_alpha(0.9);
    if !slot.gesture.live {
        let (pointer_x, pointer_y) = (inner.x + slot.pointer.0 as f32, inner.y + slot.pointer.1 as f32);
        let (start_x, start_y) = (inner.x + slot.gesture.start.0 as f32, inner.y + slot.gesture.start.1 as f32);
        match slot.gesture.kind {
            GumballHandle::MoveBody | GumballHandle::MoveX | GumballHandle::MoveY => {
                let x = if slot.gesture.kind != GumballHandle::MoveY { cx + pointer_x - start_x } else { cx };
                let y = if slot.gesture.kind != GumballHandle::MoveX { cy + pointer_y - start_y } else { cy };
                draw.push_line(cx, cy, x, y, marker, 1.5);
                ring(draw, x, y, 5.0, marker, 2.0, false);
            }
            GumballHandle::Rotate => draw.push_line(cx, cy, pointer_x, pointer_y, marker, 2.0),
            GumballHandle::ScaleX | GumballHandle::ScaleY | GumballHandle::ScaleUniform => ring(draw, cx, cy, (pointer_x - cx).hypot(pointer_y - cy), marker, 1.5, true),
        }
    }
    disc(draw, cx, cy, 3.0, marker);
}
//#endregion 🎨️Paint

#[cfg(test)]
#[path = "../../🧪️tests/🧪️wgpu-gumball-dispatch/🦀️.rs"]
mod tests;
