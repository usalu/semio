//! 🎯️ What a canvas2d context menu points at, read from the layers the scene already holds: the wgpu twin of
//! `🧱️elements/📐️Canvas2dHost/🗂️layers-session`'s `contextTarget`.

use crate::canvas2d_paint::{contours_hold, flatten, Affine, FillRule, ScenePathSegment};
use semio_ui_theme::geometry::Rect;
use serde::Deserialize;

/// 📏️ Screen pixels around a point or a line that still count as a pick.
pub const CANVAS_PICK_TOLERANCE_PX: f64 = 8.0;

/// 🫳️ The interaction domain and granularity a canvas declares for picking on its meta layer.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CanvasPickDomain {
    pub domain_id: String,
    pub granularity: String,
}

/// 🗼️ How many layers under one point a context menu can list.
pub const CANVAS_STACK_CAPACITY: usize = 32;

/// 🎯️ The layer under the pointer and every layer it covers, the ids the app shows as selected and the pick a right-click may select with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasContextTarget {
    pub hit: Option<String>,
    pub under: Vec<String>,
    pub selected: Vec<String>,
    pub pick: Option<CanvasPickDomain>,
    pub app_picks: bool,
    pub gesture_takes_secondary: bool,
}

#[derive(Default, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ContextGumball {
    #[serde(default)]
    selection_ids: Vec<String>,
}

#[derive(Default, Deserialize, Clone)]
struct ContextStroke {
    #[serde(default)]
    width: Option<f64>,
}

#[derive(Default, Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
struct ContextLayer {
    id: Option<String>,
    role: Option<String>,
    kind: Option<String>,
    visible: Option<bool>,
    overlay: Option<bool>,
    selected: Option<bool>,
    x: Option<f64>,
    y: Option<f64>,
    width: Option<f64>,
    height: Option<f64>,
    x0: Option<f64>,
    y0: Option<f64>,
    x1: Option<f64>,
    y1: Option<f64>,
    segments: Option<Vec<ScenePathSegment>>,
    transform: Option<Vec<f64>>,
    fill: Option<serde_json::Value>,
    stroke: Option<ContextStroke>,
    fill_rule: Option<String>,
    pick: Option<CanvasPickDomain>,
    pick_id: Option<String>,
    pick_select: Option<bool>,
    context_pick: Option<bool>,
    secondary_gesture: Option<bool>,
    selection_ids: Vec<String>,
    gumball: Option<ContextGumball>,
    gesture: Option<bool>,
    viewport_anchored: Option<bool>,
}

impl ContextLayer {
    fn pickable(&self) -> bool {
        self.id.is_some() && !matches!(self.role.as_deref(), Some("meta" | "overlay")) && self.overlay != Some(true) && self.visible != Some(false) && self.viewport_anchored != Some(true)
    }

    fn mark_distance(&self, camera: &Affine, screen: [f64; 2]) -> Option<(u8, f64)> {
        let scale = camera.line_scale();
        match (self.kind.as_deref(), self.x, self.y, self.x0, self.y0, self.x1, self.y1) {
            (Some("circle"), Some(x), Some(y), ..) => {
                let (width, height) = (self.width.unwrap_or(0.0), self.height.unwrap_or(0.0));
                let [cx, cy] = camera.apply([x + width / 2.0, y + height / 2.0]);
                Some((0, ((screen[0] - cx).hypot(screen[1] - cy) - width.max(height) / 2.0 * scale).max(0.0)))
            }
            (Some("line"), _, _, Some(x0), Some(y0), Some(x1), Some(y1)) => {
                let (a, b) = (camera.apply([x0, y0]), camera.apply([x1, y1]));
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let length = dx * dx + dy * dy;
                let t = if length == 0.0 { 0.0 } else { (((screen[0] - a[0]) * dx + (screen[1] - a[1]) * dy) / length).clamp(0.0, 1.0) };
                Some((1, (screen[0] - a[0] - t * dx).hypot(screen[1] - a[1] - t * dy)))
            }
            _ => None,
        }
    }

    fn path_holds(&self, camera: &Affine, screen: [f64; 2], tolerance: f64) -> bool {
        let Some(segments) = self.segments.as_deref().filter(|segments| !segments.is_empty()) else { return false };
        let contours = flatten(segments, &Affine::node(self.transform.as_deref()).then(*camera));
        let rule = self.fill.as_ref().map(|_| if self.fill_rule.as_deref() == Some("evenodd") { FillRule::EvenOdd } else { FillRule::NonZero });
        let width = self.stroke.as_ref().and_then(|stroke| stroke.width).unwrap_or(0.0);
        contours_hold(&contours, rule, screen, tolerance + width / 2.0 * camera.line_scale())
    }
}

/// 🖱️ The context target at `screen` under `camera`: a point layer first, else the nearest line, else the topmost path.
pub fn canvas_context_target(layers_json: &str, camera: &Affine, screen: [f64; 2], tolerance: f64) -> CanvasContextTarget {
    context_target_of(&serde_json::from_str::<Vec<ContextLayer>>(layers_json).unwrap_or_default(), camera, screen, tolerance)
}

fn context_target_of(layers: &[ContextLayer], camera: &Affine, screen: [f64; 2], tolerance: f64) -> CanvasContextTarget {
    let mut marks: Vec<_> = layers.iter().filter(|layer| layer.pickable()).filter_map(|layer| layer.mark_distance(camera, screen).filter(|(_, distance)| *distance <= tolerance).map(|key| (key, layer))).collect();
    marks.sort_by(|(a, _), (b, _)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let paths = layers.iter().rev().filter(|layer| layer.pickable() && layer.path_holds(camera, screen, tolerance));
    let mut under: Vec<String> = Vec::new();
    for id in marks.into_iter().map(|(_, layer)| layer).chain(paths).filter_map(|layer| layer.id.as_ref()) {
        if under.len() == CANVAS_STACK_CAPACITY { break; }
        if !under.contains(id) { under.push(id.clone()); }
    }
    let hit = under.first().cloned();
    let mut selected: Vec<String> = Vec::new();
    for layer in layers {
        let meta = layer.role.as_deref() == Some("meta");
        let ids = if meta { layer.selection_ids.iter().chain(layer.gumball.iter().flat_map(|gumball| gumball.selection_ids.iter())).cloned().collect() } else { layer.id.iter().filter(|_| layer.selected == Some(true)).cloned().collect::<Vec<_>>() };
        for id in ids {
            if !selected.contains(&id) {
                selected.push(id);
            }
        }
    }
    let metas = || layers.iter().filter(|layer| layer.role.as_deref() == Some("meta"));
    let gesture = metas().any(|layer| layer.gesture == Some(true));
    let pick = metas().next().and_then(|layer| layer.pick.clone()).filter(|_| !gesture);
    let app_picks = !gesture && metas().any(|layer| layer.context_pick == Some(true));
    let gesture_takes_secondary = gesture && metas().any(|layer| layer.secondary_gesture == Some(true));
    CanvasContextTarget { hit, under, selected, pick, app_picks, gesture_takes_secondary }
}

/// 🖱️ Whether a secondary press over these meta records is canvas input: the app asks with `secondaryPresses`, or its running gesture takes it (`secondaryGesture`).
pub fn canvas_secondary_press_reaches_the_app(meta: &[serde_json::Value]) -> bool {
    let declares = |key: &str| meta.iter().any(|layer| layer[key] == true);
    declares("secondaryPresses") || declares("gesture") && declares("secondaryGesture")
}

/// 🎥️ [`canvas_context_target`] for a surface painted at `bounds` under the camera `(x, y, zoom)`.
pub fn canvas_context_target_at(canvas: &ui_scene::Canvas2dScene, (x, y, zoom): (f64, f64, f64), bounds: Rect, point: [f64; 2]) -> CanvasContextTarget {
    let camera = Affine::camera(x, y, zoom, f64::from(bounds.x), f64::from(bounds.y), f64::from(bounds.w), f64::from(bounds.h));
    context_target_of(&semio_renderer_wgpu_scene_state::canvas_layers::<ContextLayer>(canvas), &camera, point, CANVAS_PICK_TOLERANCE_PX)
}

/// 🔀️ The merge mode of a click with these modifiers held.
pub fn canvas_pick_merge(shift: bool, control: bool) -> &'static str {
    match (shift, control) {
        (true, true) => "invertive",
        (true, false) => "additive",
        (false, true) => "subtractive",
        (false, false) => "replace",
    }
}

/// 🖱️ Whether these meta records leave selecting by click to the host (`pickSelect` with a `pick` domain): the wgpu twin of `picksOnClick`.
pub fn canvas_picks_on_click(meta: &[serde_json::Value]) -> bool {
    meta.first().is_some_and(|layer| layer["pickSelect"] == true && layer["pick"].is_object())
}

/// 🎯️ The `interactionSelect` domain and targets JSON of a primary click at `screen`: the topmost target there by `pickId`
/// (else its own id), no target over empty canvas; `None` when the host does not select on this canvas. `tolerance` is in screen pixels.
pub fn canvas_pick_select(layers_json: &str, camera: &Affine, screen: [f64; 2], tolerance: f64) -> Option<(String, String)> {
    pick_select_of(&serde_json::from_str::<Vec<ContextLayer>>(layers_json).unwrap_or_default(), camera, screen, tolerance)
}

/// 🎥️ [`canvas_pick_select`] for a surface painted at `bounds` under the camera `(x, y, zoom)`.
pub fn canvas_pick_select_at(canvas: &ui_scene::Canvas2dScene, (x, y, zoom): (f64, f64, f64), bounds: Rect, point: [f64; 2]) -> Option<(String, String)> {
    let camera = Affine::camera(x, y, zoom, f64::from(bounds.x), f64::from(bounds.y), f64::from(bounds.w), f64::from(bounds.h));
    pick_select_of(&semio_renderer_wgpu_scene_state::canvas_layers::<ContextLayer>(canvas), &camera, point, CANVAS_PICK_TOLERANCE_PX)
}

fn pick_select_of(layers: &[ContextLayer], camera: &Affine, screen: [f64; 2], tolerance: f64) -> Option<(String, String)> {
    let meta = layers.iter().find(|layer| layer.role.as_deref() == Some("meta")).filter(|meta| meta.pick_select == Some(true))?;
    let pick = meta.pick.as_ref()?;
    let hit = context_target_of(layers, camera, screen, tolerance).hit;
    let id = hit.map(|hit| layers.iter().find(|layer| layer.id.as_deref() == Some(hit.as_str())).and_then(|layer| layer.pick_id.clone()).unwrap_or(hit));
    let targets: Vec<serde_json::Value> = id.iter().map(|id| serde_json::json!({ "granularity": pick.granularity, "id": id })).collect();
    Some((pick.domain_id.clone(), serde_json::Value::Array(targets).to_string()))
}

/// 📐️ `[left, top, right, bottom]` of every drawn layer, or of the selected ones only: the wgpu twin of `canvasContentBoundsV1`.
pub fn canvas_content_bounds(layers_json: &str, selection_only: bool) -> Option<[f64; 4]> {
    content_bounds_of(&serde_json::from_str::<Vec<ContextLayer>>(layers_json).ok()?, selection_only)
}

/// 📐️ [`canvas_content_bounds`] of a published canvas.
pub fn canvas_scene_content_bounds(canvas: &ui_scene::Canvas2dScene, selection_only: bool) -> Option<[f64; 4]> {
    content_bounds_of(&semio_renderer_wgpu_scene_state::canvas_layers::<ContextLayer>(canvas), selection_only)
}

fn content_bounds_of(layers: &[ContextLayer], selection_only: bool) -> Option<[f64; 4]> {
    let selected = context_target_of(layers, &Affine::IDENTITY, [f64::NEG_INFINITY; 2], 0.0).selected;
    let mut bounds: Option<[f64; 4]> = None;
    for layer in layers.iter().filter(|layer| !matches!(layer.role.as_deref(), Some("meta" | "overlay")) && layer.visible != Some(false) && layer.viewport_anchored != Some(true)) {
        if selection_only && !layer.id.as_ref().is_some_and(|id| selected.contains(id)) {
            continue;
        }
        let mut points: Vec<[f64; 2]> = layer.segments.as_deref().map_or_else(Vec::new, |segments| flatten(segments, &Affine::node(layer.transform.as_deref())).into_iter().flat_map(|contour| contour.points).collect());
        if let (Some(x), Some(y)) = (layer.x, layer.y) {
            points.extend([[x, y], [x + layer.width.unwrap_or(0.0), y + layer.height.unwrap_or(0.0)]]);
        }
        points.extend(layer.x0.zip(layer.y0).map(|(x, y)| [x, y]));
        points.extend(layer.x1.zip(layer.y1).map(|(x, y)| [x, y]));
        for [x, y] in points.into_iter().filter(|point| point.iter().all(|value| value.is_finite())) {
            bounds = Some(bounds.map_or([x, y, x, y], |[left, top, right, bottom]| [left.min(x), top.min(y), right.max(x), bottom.max(y)]));
        }
    }
    bounds
}

/// ☑️ The id a right-click selects alone before the menu opens: the hit, unless it is already selected.
pub fn context_pick<'a>(hit: Option<&'a str>, selected: &[String]) -> Option<&'a str> {
    hit.filter(|hit| !selected.iter().any(|id| id == hit))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
