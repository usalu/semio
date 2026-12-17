//! ✍️ Editor, ink, gumball and canvas layer wire: the text editor ui state, the ink bounds and outline, the vfs focus target, the gumball state and algebra and the canvas layer wire records. See [`super`].

use super::*;

//#region ✍️TextEditorUiKit
#[derive(Clone, Debug, Default)]
pub struct TextEditorUiState {
    pub completions_open: bool,
    pub completion_index: usize,
    pub rename: Option<TextEditorRenameDraft>,
    /// 🖱️ A context-menu row this surface answers itself, parked until the next paint — the shell
    /// resolves and clears its menu without an `InputState` in hand, and every local row commits
    /// through the bounded action queue, which only the paint walk carries.
    pub pending_menu_action: Option<(String, f32, f32)>,
}

/// ✏️ One live rename gesture: the spans the commit rewrites and the name typed so far — React's
/// `renameDraft` (`{ occurrences, text }`).
#[derive(Clone, Debug)]
pub struct TextEditorRenameDraft {
    pub occurrences: Vec<(usize, usize)>,
    pub text: String,
}

pub fn text_editor_ui(host_id: &str) -> TextEditorUiState {
    SCENE_STATE.with(|cell| cell.borrow().get(host_id).map(|state| state.text_editor_ui.clone()).unwrap_or_default())
}
//#endregion ✍️TextEditorUiKit

//#region ✒️InkBounds
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InkBoundsF {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl InkBoundsF {
    pub fn contains_point(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }

    pub fn intersects(&self, other: &InkBoundsF) -> bool {
        self.x < other.x + other.w && self.x + self.w > other.x && self.y < other.y + other.h && self.y + self.h > other.y
    }
}
//#endregion ✒️InkBounds

//#region 🖋️InkOutline
pub fn draw_ink_rect_outline(draw: &mut semio_ui_draw_contract::DrawList, x: f32, y: f32, w: f32, h: f32, color: Rgba, width: f32) {
    draw.push_line(x, y, x + w, y, color, width);
    draw.push_line(x + w, y, x + w, y + h, color, width);
    draw.push_line(x + w, y + h, x, y + h, color, width);
    draw.push_line(x, y + h, x, y, color, width);
}
//#endregion 🖋️InkOutline

//#region 🧩️VfsFocusKit
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VfsAccessibilityFocusTarget {
    pub row_id: String,
    pub kind: VfsAccessibilityControlKind,
}
//#endregion 🧩️VfsFocusKit

//#region 📐️GumballState
pub const MOVE_EPSILON: f64 = 1e-9;

pub const TURN_EPSILON: f64 = 1e-6;

/// 🎛️ The handle set a gumball arms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GumballConfig {
    pub move_axes: bool,
    pub rotate: bool,
    pub scale_axes: bool,
    pub scale_uniform: bool,
}

/// 🗺️ The affine map from model to layer units per axis: `layer = model × scale + offset`.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct ModelToLayer {
    pub scale: [f64; 2],
    pub offset: [f64; 2],
}

/// 🔭️ The host view the gumball is painted and measured in: the camera and the canvas's logical size, points local to
/// the canvas's top-left corner (`Canvas2dHost`'s `worldToScreenLogical`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GumballView {
    pub camera_x: f64,
    pub camera_y: f64,
    pub zoom: f64,
    pub width: f64,
    pub height: f64,
}

impl GumballView {
    pub(super) fn zoom(&self) -> f64 {
        if self.zoom == 0.0 || self.zoom.is_nan() {
            1.0
        } else {
            self.zoom
        }
    }

    pub(super) fn world_to_screen(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.camera_x) * self.zoom() + self.width * 0.5, (y - self.camera_y) * self.zoom() + self.height * 0.5)
    }

    pub(super) fn screen_to_world(&self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.width * 0.5) / self.zoom() + self.camera_x, (y - self.height * 0.5) / self.zoom() + self.camera_y)
    }
}

/// ✋️ One gumball handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GumballHandle {
    MoveBody,
    MoveX,
    MoveY,
    Rotate,
    ScaleX,
    ScaleY,
    ScaleUniform,
}

impl GumballHandle {
    /// 🎚️ The verb the handle drags with.
    pub fn verb(self) -> &'static str {
        match self {
            Self::MoveBody | Self::MoveX | Self::MoveY => "translateSelection",
            Self::Rotate => "rotateSelection",
            Self::ScaleX | Self::ScaleY | Self::ScaleUniform => "scaleSelection",
        }
    }

    pub fn enabled(self, config: &GumballConfig) -> bool {
        match self {
            Self::MoveBody | Self::MoveX | Self::MoveY => config.move_axes,
            Self::ScaleX | Self::ScaleY => config.scale_axes,
            Self::ScaleUniform => config.scale_uniform,
            Self::Rotate => config.rotate,
        }
    }
}

/// 📍️ The pivot in local screen pixels under `view`.
pub fn pivot_screen(pivot_layer: [f64; 2], view: &GumballView) -> (f64, f64) {
    view.world_to_screen(pivot_layer[0], pivot_layer[1])
}

//#region 🧮️Algebra
/// 🎬️ A pose delta in model units: an offset, a turn or a pair of factors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GumballMotion {
    Translate { dx: f64, dy: f64 },
    Rotate { angle: f64 },
    Scale { sx: f64, sy: f64 },
}

/// 🤏️ One gumball gesture in flight: the handle, the local press point, the pivot, the map, the pinned ids, whether it
/// streams, the last cumulative pose delta and whether a stream tick went out.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct GumballGestureActions { pub translate: String, pub rotate: String, pub scale: String, pub abort: String }

#[derive(Clone, Debug, PartialEq)]
pub struct GumballGesture {
    pub kind: GumballHandle,
    pub start: (f64, f64),
    pub pivot_layer: [f64; 2],
    pub model_to_layer: ModelToLayer,
    pub ids: Vec<String>,
    pub live: bool,
    pub gesture_actions: Option<GumballGestureActions>,
    pub total: Option<GumballMotion>,
    pub streamed: bool,
}

fn layer_to_model(map: &ModelToLayer, (x, y): (f64, f64)) -> (f64, f64) {
    ((x - map.offset[0]) / map.scale[0], (y - map.offset[1]) / map.scale[1])
}

fn wrap_angle(angle: f64) -> f64 {
    angle - 2.0 * std::f64::consts::PI * (angle / (2.0 * std::f64::consts::PI)).round()
}

/// 🧮️ The cumulative pose delta from the press to local `(x, y)` — a turn unwrapped against the last total; `None` when
/// it moves nothing.
pub fn total(gesture: &GumballGesture, view: &GumballView, x: f64, y: f64) -> Option<GumballMotion> {
    let pivot = pivot_screen(gesture.pivot_layer, view);
    let (start_x, start_y) = gesture.start;
    match gesture.kind {
        GumballHandle::MoveBody | GumballHandle::MoveX | GumballHandle::MoveY => {
            let before = layer_to_model(&gesture.model_to_layer, view.screen_to_world(start_x, start_y));
            let after = layer_to_model(&gesture.model_to_layer, view.screen_to_world(x, y));
            let dx = if gesture.kind != GumballHandle::MoveY { after.0 - before.0 } else { 0.0 };
            let dy = if gesture.kind != GumballHandle::MoveX { after.1 - before.1 } else { 0.0 };
            (dx.abs() >= MOVE_EPSILON || dy.abs() >= MOVE_EPSILON).then_some(GumballMotion::Translate { dx, dy })
        }
        GumballHandle::Rotate => {
            let raw = (y - pivot.1).atan2(x - pivot.0) - (start_y - pivot.1).atan2(start_x - pivot.0);
            let previous = match gesture.total {
                Some(GumballMotion::Rotate { angle }) => angle,
                _ => 0.0,
            };
            let angle = previous + wrap_angle(raw - previous);
            (angle.abs() >= TURN_EPSILON).then_some(GumballMotion::Rotate { angle })
        }
        GumballHandle::ScaleX | GumballHandle::ScaleY | GumballHandle::ScaleUniform => {
            let reach0 = (start_x - pivot.0).hypot(start_y - pivot.1);
            let reach1 = (x - pivot.0).hypot(y - pivot.1);
            let ratio = if reach0 > 1e-6 { reach1 / reach0 } else { 1.0 };
            let (sx, sy) = match gesture.kind {
                GumballHandle::ScaleUniform => (ratio, ratio),
                GumballHandle::ScaleX => (ratio, 1.0),
                _ => (1.0, ratio),
            };
            ((ratio - 1.0).abs() >= TURN_EPSILON).then_some(GumballMotion::Scale { sx, sy })
        }
    }
}
//#endregion Algebra

//#region 🖱️Input
/// 🪪️ The one gumball gesture the canvas owns: its pointer, window, host and document generation, the scene's address,
/// the gesture and the last local pointer (the ghost's anchor).
#[derive(Clone, Debug)]
pub struct GumballSlot {
    pub pointer_id: ui_render::PointerId,
    pub window_id: String,
    pub host_id: String,
    pub document_generation: u64,
    pub controller_id: String,
    pub surface_id: String,
    pub view: GumballView,
    pub gesture: GumballGesture,
    pub pointer: (f64, f64),
    pub cancellation_requested: bool,
}

thread_local! {
    pub static GUMBALL: RefCell<Option<GumballSlot>> = const { RefCell::new(None) };
}

/// 🚩️ Asks the next terminal step to cancel the gesture `matches(window_id, host_id, document_generation)` selects.
pub fn request_cancel(mut matches: impl FnMut(&str, &str, u64) -> bool) {
    GUMBALL.with(|cell| {
        if let Some(slot) = cell.borrow_mut().as_mut().filter(|slot| matches(&slot.window_id, &slot.host_id, slot.document_generation)) {
            slot.cancellation_requested = true;
        }
    });
}
//#endregion Input
//#endregion 📐️GumballState

//#region 🖌️CanvasLayerWire
#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CanvasFillJson {
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub color: Option<Vec<f64>>,
    #[serde(default)]
    pub x1: f64,
    #[serde(default)]
    pub y1: f64,
    #[serde(default)]
    pub x2: f64,
    #[serde(default)]
    pub y2: f64,
    #[serde(default)]
    pub cx: f64,
    #[serde(default)]
    pub cy: f64,
    #[serde(default)]
    pub r: f64,
    #[serde(default)]
    pub stops: Vec<CanvasGradientStopJson>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CanvasGradientStopJson {
    #[serde(default)]
    pub offset: f64,
    #[serde(default)]
    pub color: Option<Vec<f64>>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CanvasStrokeJson {
    #[serde(default)]
    pub color: Option<Vec<f64>>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub dash: Option<Vec<f64>>,
    #[serde(default)]
    pub dash_offset: Option<f64>,
    #[serde(default)]
    pub miter_limit: Option<f64>,
    #[serde(default)]
    pub cap: Option<String>,
    #[serde(default)]
    pub join: Option<String>,
    #[serde(default)]
    pub screen_space: bool,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CanvasImageFieldJson {
    #[serde(default)]
    pub asset_id: Option<String>,
    #[serde(default)]
    pub src: Option<String>,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct CanvasTextFieldJson {
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub size: Option<f64>,
    pub font_family: TextFace,
}

/// 🌿 One compound clip in canvas coordinates.
#[derive(Clone, Debug, Deserialize)]
pub struct CanvasClipPathJson {
    pub segments: Vec<crate::canvas2d_paint::ScenePathSegment>,
    #[serde(default, rename = "fillRule")]
    pub fill_rule: Option<String>,
}

#[derive(Deserialize)]
pub struct CanvasLayer {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub height: f64,
    #[serde(default)]
    pub x0: Option<f64>,
    #[serde(default)]
    pub y0: Option<f64>,
    #[serde(default)]
    pub x1: Option<f64>,
    #[serde(default)]
    pub y1: Option<f64>,
    #[serde(default, rename = "dataUrl")]
    pub data_url: Option<String>,
    #[serde(default)]
    pub points: Option<Vec<[f64; 2]>>,
    #[serde(default)]
    pub seams: Option<Vec<u8>>,
    /** 🗒️ `role === "meta"` marks a non-visual bookkeeping record (e.g. carries the host's active
     * pointer-tool id) — filtered from rendering, matches `JsonLayersCanvasSession.renderFrame`'s
     * `records.find(role === "meta")` / `layers.filter(role !== "meta")` split. */
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub(crate) utility: Option<String>,
    #[serde(default)]
    pub gumball: CanvasGumballValue,
    #[serde(default)]
    pub visible: Option<bool>,
    #[serde(default)]
    pub opacity: Option<f32>,
    #[serde(default, rename = "blendMode")]
    pub blend_mode: Option<String>,
    #[serde(default)]
    pub groups: Vec<CanvasGroup>,
    #[serde(default)]
    pub selected: Option<bool>,
    #[serde(default)]
    pub fill: Option<CanvasFillJson>,
    #[serde(default)]
    pub stroke: Option<CanvasStrokeJson>,
    #[serde(default)]
    pub image: Option<CanvasImageFieldJson>,
    #[serde(default)]
    pub text: Option<CanvasTextFieldJson>,
    #[serde(default)]
    pub segments: Option<Vec<crate::canvas2d_paint::ScenePathSegment>>,
    #[serde(default)]
    pub transform: Option<Vec<f64>>,
    #[serde(default, rename = "clipRect")]
    pub clip_rect: Option<[f64; 4]>,
    #[serde(default, rename = "clipPolygons")]
    pub clip_polygons: Option<Vec<[[f64; 2]; 4]>>,
    #[serde(default, rename = "clipPaths")]
    pub clip_paths: Option<Vec<CanvasClipPathJson>>,
    #[serde(default, rename = "fillRule")]
    pub fill_rule: Option<String>,
}
//#endregion 🖌️CanvasLayerWire

/// 🧬 Authored membership itself requests an isolated compositing scope.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CanvasGroup {
    pub id: String,
    pub opacity: f32,
    pub blend_mode: String,
}

/// 🎨 A validated isolated surface, composited once against its parent at close.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasScope {
    pub identity: CanvasScopeIdentity,
    pub opacity: f32,
    pub blend_mode: String,
}

/// 🪪 Distinguishes authored group identities from per-layer surfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanvasScopeIdentity {
    Group(String),
    Layer(usize),
}

/// 📜 Ordered operations carry layer indices into the same resolved frame.
#[derive(Clone, Debug, PartialEq)]
pub enum CanvasScopeOp {
    Begin(CanvasScope),
    Paint(usize),
    End(CanvasScopeIdentity),
}

/// ⚠️ Rejects the entire plan before the caller emits any packet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanvasScopeError {
    InvalidGroup,
    InvalidLayer,
    InconsistentGroup,
    ReenteredGroup,
    DepthExceeded,
}

fn canvas_scope_blend(mode: &str) -> bool {
    matches!(mode, "normal" | "multiply" | "screen" | "overlay" | "darken" | "lighten" | "color-dodge" | "color-burn" | "hard-light" | "soft-light" | "difference" | "exclusion" | "hue" | "saturation" | "color" | "luminosity")
}

fn canvas_scope_opacity(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

/// 🧭 Plans painter-ordered isolated ancestry and node surfaces without mutating a draw list.
pub fn canvas_scope_plan(layers: &[CanvasLayer], max_depth: usize) -> Result<Vec<CanvasScopeOp>, CanvasScopeError> {
    use std::collections::{HashMap, HashSet};
    let mut plan = Vec::new();
    let mut open: Vec<CanvasGroup> = Vec::new();
    let mut seen: HashMap<&str, (&CanvasGroup, Vec<&str>)> = HashMap::new();
    let mut closed = HashSet::new();
    for (index, layer) in layers.iter().enumerate() {
        if layer.role.as_deref() == Some("meta") || layer.visible == Some(false) { continue; }
        let mut path = HashSet::new();
        for (depth, group) in layer.groups.iter().enumerate() {
            if group.id.is_empty() || !path.insert(group.id.as_str()) || !canvas_scope_opacity(group.opacity) || !canvas_scope_blend(&group.blend_mode) {
                return Err(CanvasScopeError::InvalidGroup);
            }
            let parent: Vec<_> = layer.groups[..depth].iter().map(|g| g.id.as_str()).collect();
            if let Some((previous, prior_parent)) = seen.get(group.id.as_str()) {
                if *previous != group || *prior_parent != parent { return Err(CanvasScopeError::InconsistentGroup); }
            } else {
                seen.insert(&group.id, (group, parent));
            }
        }
        let opacity = layer.opacity.unwrap_or(1.0);
        let blend = layer.blend_mode.as_deref().unwrap_or("normal");
        if !canvas_scope_opacity(opacity) || !canvas_scope_blend(blend) { return Err(CanvasScopeError::InvalidLayer); }
        let node_scope = opacity != 1.0 || blend != "normal";
        if layer.groups.len() + usize::from(node_scope) > max_depth { return Err(CanvasScopeError::DepthExceeded); }
        let common = open.iter().zip(&layer.groups).take_while(|(a, b)| a.id == b.id).count();
        for group in open.drain(common..).rev() {
            closed.insert(group.id.clone());
            plan.push(CanvasScopeOp::End(CanvasScopeIdentity::Group(group.id)));
        }
        for group in &layer.groups[common..] {
            if closed.contains(&group.id) { return Err(CanvasScopeError::ReenteredGroup); }
            plan.push(CanvasScopeOp::Begin(CanvasScope { identity: CanvasScopeIdentity::Group(group.id.clone()), opacity: group.opacity, blend_mode: group.blend_mode.clone() }));
            open.push(group.clone());
        }
        let identity = CanvasScopeIdentity::Layer(index);
        if node_scope {
            plan.push(CanvasScopeOp::Begin(CanvasScope { identity: identity.clone(), opacity, blend_mode: blend.to_owned() }));
        }
        plan.push(CanvasScopeOp::Paint(index));
        if node_scope { plan.push(CanvasScopeOp::End(identity)); }
    }
    for group in open.into_iter().rev() { plan.push(CanvasScopeOp::End(CanvasScopeIdentity::Group(group.id))); }
    Ok(plan)
}


/// 🧿 The gumball record of a `meta:gumball` layer.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GumballMeta {
    pub active: bool,
    #[serde(default)] pub live_dispatch: bool,
    #[serde(default)] pub gesture_actions: Option<GumballGestureActions>,
    pub pivot_layer: [f64; 2],
    #[serde(default)] pub model_to_layer: Option<ModelToLayer>,
    #[serde(default)] pub bodies: Vec<[f64; 4]>,
    pub selection_ids: Vec<String>,
    pub config: GumballConfig,
}

/// 🧾 Keeps malformed gumball metadata distinct from a missing or null value.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum CanvasGumballValue { #[default] Absent, Invalid, Valid(GumballMeta) }

impl<'de> serde::Deserialize<'de> for CanvasGumballValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw: Box<serde_json::value::RawValue> = serde::Deserialize::deserialize(deserializer)?;
        Ok(match serde_json::from_str::<Option<GumballMeta>>(raw.get()) {
            Ok(None) => Self::Absent,
            Ok(Some(value)) => Self::Valid(value),
            Err(_) => Self::Invalid,
        })
    }
}


use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::mem::{ManuallyDrop, size_of};

/// ❓ A physical allocation extent could not be represented.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasLayerRetirementBlocker {
    Capacity,
}

/// 🧯 Preserves a typed close refusal or effect failure for a partially completed batch.
#[derive(Debug)]
pub enum CanvasLayerRetirementBatchError { Layer(CanvasLayerRetirementBlocker), Effect(semio_framework_value::ValueError) }

enum CanvasLayerWork<'a> {
    String(&'a mut String), Numbers(&'a mut Vec<f64>), Points(&'a mut Vec<[f64; 2]>),
    Bytes(&'a mut Vec<u8>), Polygons(&'a mut Vec<[[f64; 2]; 4]>),
    Segments(&'a mut Vec<crate::canvas2d_paint::ScenePathSegment>),
    Groups(&'a mut Vec<CanvasGroup>), Stops(&'a mut Vec<CanvasGradientStopJson>), Strings(&'a mut Vec<String>), Bodies(&'a mut Vec<[f64; 4]>),
    Clips(&'a mut Vec<CanvasClipPathJson>),
}

fn vec_release<T>(value: &Vec<T>) -> Option<usize> {
    if value.is_empty() { value.capacity().checked_mul(size_of::<T>()) } else { Some(0) }
}

impl CanvasLayerWork<'_> {
    fn release(&self) -> Option<usize> {
        match self {
            Self::String(value) => Some(value.capacity()), Self::Numbers(value) => vec_release(value),
            Self::Points(value) => vec_release(value), Self::Bytes(value) => vec_release(value),
            Self::Polygons(value) => vec_release(value), Self::Segments(value) => vec_release(value),
            Self::Groups(value) => vec_release(value), Self::Stops(value) => vec_release(value), Self::Strings(value) => vec_release(value), Self::Bodies(value) => vec_release(value), Self::Clips(value) => vec_release(value),
        }
    }
    fn retire(self) {
        macro_rules! vector { ($value:expr) => { if $value.is_empty() { drop(std::mem::take($value)); } else { $value.pop(); } }; }
        match self {
            Self::String(value) => drop(std::mem::take(value)), Self::Numbers(value) => vector!(value),
            Self::Points(value) => vector!(value), Self::Bytes(value) => vector!(value), Self::Polygons(value) => vector!(value),
            Self::Segments(value) => vector!(value), Self::Groups(value) => vector!(value), Self::Stops(value) => vector!(value), Self::Strings(value) => vector!(value), Self::Bodies(value) => vector!(value), Self::Clips(value) => vector!(value),
        }
    }
}

fn canvas_layer_next_work(layer: &mut CanvasLayer) -> Option<CanvasLayerWork<'_>> {
    macro_rules! string { ($value:expr) => { if $value.capacity() != 0 { return Some(CanvasLayerWork::String($value)); } }; }
    macro_rules! optional_string { ($value:expr) => { if let Some(value) = $value.as_mut() { string!(value); } }; }
    macro_rules! vector { ($value:expr, $kind:ident) => { if !$value.is_empty() || $value.capacity() != 0 { return Some(CanvasLayerWork::$kind($value)); } }; }
    macro_rules! optional_vector { ($value:expr, $kind:ident) => { if let Some(value) = $value.as_mut() { vector!(value, $kind); } }; }
    macro_rules! segments { ($value:expr) => {
        if $value.last().is_some_and(|segment| segment.kind.capacity() != 0) { return Some(CanvasLayerWork::String(&mut $value.last_mut().expect("segment").kind)); }
        vector!($value, Segments);
    }; }
    string!(&mut layer.kind); string!(&mut layer.id); string!(&mut layer.name);
    optional_string!(layer.data_url); optional_string!(layer.role); optional_string!(layer.utility);
    optional_string!(layer.blend_mode); optional_string!(layer.fill_rule);
    optional_vector!(layer.points, Points); optional_vector!(layer.seams, Bytes); optional_vector!(layer.transform, Numbers); optional_vector!(layer.clip_polygons, Polygons);
    if let Some(value) = layer.segments.as_mut() { segments!(value); }
    if layer.groups.last().is_some_and(|group| group.id.capacity() != 0) { return Some(CanvasLayerWork::String(&mut layer.groups.last_mut().expect("group").id)); }
    if layer.groups.last().is_some_and(|group| group.blend_mode.capacity() != 0) { return Some(CanvasLayerWork::String(&mut layer.groups.last_mut().expect("group").blend_mode)); }
    vector!(&mut layer.groups, Groups);
    if let Some(fill) = layer.fill.as_mut() {
        optional_string!(fill.kind); optional_vector!(fill.color, Numbers);
        if fill.stops.last().and_then(|stop| stop.color.as_ref()).is_some_and(|color| !color.is_empty() || color.capacity() != 0) {
            return Some(CanvasLayerWork::Numbers(fill.stops.last_mut().expect("stop").color.as_mut().expect("color")));
        }
        vector!(&mut fill.stops, Stops);
    }
    if let Some(stroke) = layer.stroke.as_mut() {
        optional_vector!(stroke.color, Numbers); optional_vector!(stroke.dash, Numbers); optional_string!(stroke.cap); optional_string!(stroke.join);
    }
    if let Some(image) = layer.image.as_mut() { optional_string!(image.asset_id); optional_string!(image.src); }
    if let Some(text) = layer.text.as_mut() { optional_string!(text.content); }
    if let Some(clips) = layer.clip_paths.as_mut() {
        if clips.last().is_some_and(|clip| !clip.segments.is_empty() || clip.segments.capacity() != 0) { segments!(&mut clips.last_mut().expect("clip").segments); }
        if clips.last().is_some_and(|clip| clip.fill_rule.as_ref().is_some_and(|rule| rule.capacity() != 0)) { return Some(CanvasLayerWork::String(clips.last_mut().expect("clip").fill_rule.as_mut().expect("rule"))); }
        vector!(clips, Clips);
    }
    if let CanvasGumballValue::Valid(meta) = &mut layer.gumball {
        if let Some(actions) = meta.gesture_actions.as_mut() { string!(&mut actions.translate); string!(&mut actions.rotate); string!(&mut actions.scale); string!(&mut actions.abort); }
        if meta.selection_ids.last().is_some_and(|id| id.capacity() != 0) { return Some(CanvasLayerWork::String(meta.selection_ids.last_mut().expect("selection"))); }
        vector!(&mut meta.selection_ids, Strings); vector!(&mut meta.bodies, Bodies);
    }
    None
}

fn canvas_layer_next_release(layer: &CanvasLayer) -> Result<Option<usize>, CanvasLayerRetirementBlocker> {
    macro_rules! string { ($value:expr) => { if $value.capacity() != 0 { return Ok(Some($value.capacity())); } }; }
    macro_rules! optional_string { ($value:expr) => { if let Some(value) = $value.as_ref() { string!(value); } }; }
    macro_rules! vector { ($value:expr) => { if !$value.is_empty() || $value.capacity() != 0 { return vec_release($value).map(Some).ok_or(CanvasLayerRetirementBlocker::Capacity); } }; }
    macro_rules! optional_vector { ($value:expr) => { if let Some(value) = $value.as_ref() { vector!(value); } }; }
    macro_rules! segments { ($value:expr) => {
        if let Some(segment) = $value.last() { string!(&segment.kind); }
        vector!($value);
    }; }
    string!(&layer.kind); string!(&layer.id); string!(&layer.name);
    optional_string!(layer.data_url); optional_string!(layer.role); optional_string!(layer.utility);
    optional_string!(layer.blend_mode); optional_string!(layer.fill_rule);
    optional_vector!(layer.points); optional_vector!(layer.seams); optional_vector!(layer.transform); optional_vector!(layer.clip_polygons);
    if let Some(value) = layer.segments.as_ref() { segments!(value); }
    if let Some(group) = layer.groups.last() { string!(&group.id); string!(&group.blend_mode); }
    vector!(&layer.groups);
    if let Some(fill) = layer.fill.as_ref() {
        optional_string!(fill.kind); optional_vector!(fill.color);
        if let Some(stop) = fill.stops.last() { optional_vector!(stop.color); }
        vector!(&fill.stops);
    }
    if let Some(stroke) = layer.stroke.as_ref() {
        optional_vector!(stroke.color); optional_vector!(stroke.dash); optional_string!(stroke.cap); optional_string!(stroke.join);
    }
    if let Some(image) = layer.image.as_ref() { optional_string!(image.asset_id); optional_string!(image.src); }
    if let Some(text) = layer.text.as_ref() { optional_string!(text.content); }
    if let Some(clips) = layer.clip_paths.as_ref() {
        if let Some(clip) = clips.last() { segments!(&clip.segments); optional_string!(clip.fill_rule); }
        vector!(clips);
    }
    if let CanvasGumballValue::Valid(meta) = &layer.gumball {
        if let Some(actions) = meta.gesture_actions.as_ref() { string!(&actions.translate); string!(&actions.rotate); string!(&actions.scale); string!(&actions.abort); }
        if let Some(id) = meta.selection_ids.last() { string!(id); }
        vector!(&meta.selection_ids); vector!(&meta.bodies);
    }
    Ok(None)
}

/// 📦 Owns a layer until all typed fields have retired.
pub struct CanvasLayerRetirement { layer: ManuallyDrop<CanvasLayer>, terminal: bool }

impl CanvasLayerRetirement {
    /// 📥 Transfers the original layer without cloning it.
    pub fn new(layer: CanvasLayer) -> Self { Self { layer: ManuallyDrop::new(layer), terminal: false } }
    /// 🏁 Reports whether the original layer has been fully retired.
    pub fn is_empty(&self) -> bool { self.terminal }
    /// 📏 Quotes the next typed unit without changing its owner.
    pub fn next_demand(&self) -> Result<RetainedCloneGrant, CanvasLayerRetirementBlocker> {
        if self.terminal { return Ok(RetainedCloneGrant::default()); }
        if let Some(release) = canvas_layer_next_release(&self.layer)? {
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 4, ..Default::default() });
        }
        Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() })
    }
    /// 🔂 Retires a bounded run on the same original effect, preserving every admitted receipt.
    pub fn close_batch(&mut self, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>, maximum_steps:usize) -> Result<(bool,RetainedCloneProgress),(CanvasLayerRetirementBatchError,RetainedCloneProgress)> {
        let mut left=effect.grant();let mut total=RetainedCloneProgress::default();
        let overhead=size_of::<RetainedCloneGrant>()+size_of::<RetainedCloneProgress>()+size_of::<bool>();
        for _ in 0..maximum_steps.min(16) {
            if self.is_empty(){return Ok((true,total))}
            let demand=self.next_demand().map_err(|error|(CanvasLayerRetirementBatchError::Layer(error),total))?;
            let Some(copy)=demand.maximum_copy_bytes.checked_add(overhead) else{return Err((CanvasLayerRetirementBatchError::Layer(CanvasLayerRetirementBlocker::Capacity),total))};
            if left.maximum_items<demand.maximum_items.saturating_add(1)||left.maximum_copy_bytes<copy||left.maximum_capacity_bytes<demand.maximum_capacity_bytes||left.maximum_release_bytes<demand.maximum_release_bytes||left.maximum_depth<demand.maximum_depth{return Ok((false,total))}
            match effect.performed(1){Ok(true)=>{},Ok(false)=>return Ok((false,total)),Err(error)=>return Err((CanvasLayerRetirementBatchError::Effect(error),total))}
            let (done,mut progress)=self.close_step(left).map_err(|error|(CanvasLayerRetirementBatchError::Layer(error),total))?;
            progress.copied_items+=1;progress.copied_bytes+=overhead;
            total=total.checked_add(progress).map_err(|error|(CanvasLayerRetirementBatchError::Effect(error),total))?;
            left.maximum_items-=progress.copied_items;left.maximum_copy_bytes-=progress.copied_bytes;left.maximum_capacity_bytes-=progress.retained_capacity_bytes;left.maximum_release_bytes-=progress.released_bytes;
            if done{return Ok((true,total))}
        }
        Ok((self.is_empty(),total))
    }

    /// 🧩 Releases one quoted typed allocation or empty item.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), CanvasLayerRetirementBlocker> {
        let demand = self.next_demand()?;
        if self.terminal { return Ok((true, RetainedCloneProgress::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Ok((false, RetainedCloneProgress::default())); }
        if let Some(work) = canvas_layer_next_work(&mut self.layer) {
            if demand.maximum_depth != 4 || work.release() != Some(demand.maximum_release_bytes) { return Err(CanvasLayerRetirementBlocker::Capacity); }
            work.retire();
        } else {
            if demand.maximum_depth != 1 || demand.maximum_release_bytes != 0 { return Err(CanvasLayerRetirementBlocker::Capacity); }
            unsafe { ManuallyDrop::drop(&mut self.layer) }; self.terminal = true;
        }
        Ok((self.terminal, RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasLayerRetirement {
    fn drop(&mut self) {
        if !self.terminal && !std::thread::panicking() { panic!("Canvas layer abandoned before retirement"); }
    }
}

mod bounded_layer_projection {
    use super::*;

use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{DslValue, RetainedAllocationEffect, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasLayerProjectionStep { Pending, Complete, Invalid, Unsupported }

/// 🧮 Holds only an index; input and output remain with their explicit owners.
pub struct CanvasLayerProjection { index: usize, seen: u32, group: usize, group_field: usize, group_seen: u8, in_groups: bool, group_active: bool, segment: usize, segment_field: usize, segment_seen: u16, in_segments: bool, segment_active: bool, clips: bool, clip_index: usize, clip_field: usize, clip_seen: u8, clip_active: bool, vector: Option<VectorKind>, vector_index: usize, nested: Option<NestedKind>, nested_field: usize, nested_seen: u16, nested_vector: Option<NestedVector>, nested_vector_index: usize, stops: bool, stop_index: usize, stop_field: usize, stop_seen: u8, stop_active: bool, gumball: bool, gumball_field: usize, gumball_seen: u8, gumball_sub: Option<GumballSub>, gumball_sub_field: usize, gumball_sub_seen: u8, gumball_vector: Option<GumballVector>, gumball_vector_index: usize, terminal: Option<CanvasLayerProjectionStep> }

#[derive(Clone, Copy)]
enum VectorKind { Points, Seams, Transform, Polygons }
#[derive(Clone, Copy)]
enum NestedKind { Image, Text, Stroke, Fill }
#[derive(Clone, Copy)]
enum NestedVector { StrokeColor, StrokeDash, FillColor, StopColor }
#[derive(Clone, Copy)]
enum GumballSub { Actions, Model, Config }
#[derive(Clone, Copy)]
enum GumballVector { Ids, Bodies }
enum Backing<T> { Denied, Failed, Ready(Vec<T>, usize) }
fn backing<T>(count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Backing<T> {
    if count == 0 { return Backing::Ready(Vec::new(), 0); }
    let Ok(layout)=std::alloc::Layout::array::<T>(count) else { return Backing::Failed; };
    if effect.grant().maximum_capacity_bytes < layout.size() || effect.actual().is_some() { return Backing::Denied; }
    let pointer=unsafe { std::alloc::alloc(layout) }.cast::<T>();
    *effect.actual()=Some(if pointer.is_null(){0}else{layout.size()});
    if pointer.is_null() { return Backing::Failed; }
    Backing::Ready(unsafe { Vec::from_raw_parts(pointer,0,count) },layout.size())
}

fn optional_number(value: &DslValue) -> Result<Option<f64>, ()> { match value { DslValue::Null => Ok(None), DslValue::Number(number) => Ok(Some(number.as_f64())), _ => Err(()) } }
fn optional_bool(value: &DslValue) -> Result<Option<bool>, ()> { match value { DslValue::Null => Ok(None), DslValue::Bool(value) => Ok(Some(*value)), _ => Err(()) } }
fn optional_string(value: &mut DslValue) -> Result<Option<String>, ()> { match value { DslValue::Null => Ok(None), DslValue::String(value) => Ok(Some(std::mem::take(value))), _ => Err(()) } }
fn optional_pair(value: &DslValue) -> Result<Option<[f64; 2]>, ()> {
    match value { DslValue::Null => Ok(None), DslValue::Array(items) if items.len() == 2 => match (&items[0], &items[1]) { (DslValue::Number(x), DslValue::Number(y)) => Ok(Some([x.as_f64(), y.as_f64()])), _ => Err(()) }, _ => Err(()) }
}
fn rectangle(value: &DslValue) -> Result<Option<[f64; 4]>, ()> {
    match value { DslValue::Null => Ok(None), DslValue::Array(items) if items.len()==4 => { let mut out=[0.0;4]; for (slot,item) in out.iter_mut().zip(items) { *slot=match item { DslValue::Number(n)=>n.as_f64(),_=>return Err(()) }; } Ok(Some(out)) }, _=>Err(()) }
}
fn polygon(value: &DslValue) -> Result<[[f64; 2]; 4], ()> {
    let DslValue::Array(items)=value else{return Err(())};if items.len()!=4{return Err(())}let mut out=[[0.0;2];4];for (slot,item) in out.iter_mut().zip(items){*slot=optional_pair(item)?.ok_or(())?;}Ok(out)
}

impl CanvasLayerProjection {
    pub fn new() -> Self { Self { index: 0, seen: 0, group: 0, group_field: 0, group_seen: 0, in_groups: false, group_active: false, segment: 0, segment_field: 0, segment_seen: 0, in_segments: false, segment_active: false, clips: false, clip_index: 0, clip_field: 0, clip_seen: 0, clip_active: false, vector: None, vector_index: 0, nested: None, nested_field: 0, nested_seen: 0, nested_vector: None, nested_vector_index: 0, stops: false, stop_index: 0, stop_field: 0, stop_seen: 0, stop_active: false, gumball: false, gumball_field: 0, gumball_seen: 0, gumball_sub: None, gumball_sub_field: 0, gumball_sub_seen: 0, gumball_vector: None, gumball_vector_index: 0, terminal: None } }
    pub fn is_complete(&self) -> bool { self.terminal == Some(CanvasLayerProjectionStep::Complete) }

    pub fn new_target(effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(CanvasLayer, RetainedCloneProgress)>, ValueError> {
        let bytes = std::mem::size_of::<CanvasLayer>(); let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        let target = CanvasLayer { kind: String::new(), id: String::new(), name: String::new(), x: 0.0, y: 0.0, width: 0.0, height: 0.0, x0: None, y0: None, x1: None, y1: None, data_url: None, points: None, seams: None, role: None, utility: None, gumball: Default::default(), visible: None, opacity: None, blend_mode: None, groups: Vec::new(), selected: None, fill: None, stroke: None, image: None, text: None, segments: None, transform: None, clip_rect: None, clip_polygons: None, clip_paths: None, fill_rule: None };
        Ok(Some((target, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    pub fn step(&mut self, source: &mut ControlledRetirement<DslValue>, target: &mut CanvasLayer, effect: &mut RetainedAllocationEffect<'_>) -> Result<(CanvasLayerProjectionStep, RetainedCloneProgress), ValueError> {
        use CanvasLayerProjectionStep::*;
        if let Some(result) = self.terminal { return Ok((result, Default::default())); }
        let bytes = std::mem::size_of::<Self>() + std::mem::size_of::<String>() + std::mem::size_of::<Option<bool>>() + std::mem::size_of::<CanvasGroup>() + std::mem::size_of::<crate::canvas2d_paint::ScenePathSegment>() + std::mem::size_of::<CanvasImageFieldJson>() + std::mem::size_of::<CanvasTextFieldJson>() + std::mem::size_of::<CanvasStrokeJson>() + std::mem::size_of::<CanvasFillJson>() + std::mem::size_of::<CanvasGradientStopJson>() + std::mem::size_of::<CanvasClipPathJson>() + std::mem::size_of::<GumballMeta>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok((Pending, Default::default())); }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        let Some(DslValue::Object(fields)) = source.original_mut() else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
        let Some((key, value)) = fields.get_mut(self.index) else { self.terminal = Some(Complete); return Ok((Complete, progress)); };
        if self.gumball {
            let DslValue::Object(fields)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let Some((name,value))=fields.get_mut(self.gumball_field) else {if self.gumball_seen & 201 != 201 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball=false;self.index+=1;self.seen|=2147483648;return Ok((Pending,progress));};
            let CanvasGumballValue::Valid(meta)=&mut target.gumball else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let bit=match name.as_str(){"active"=>1,"liveDispatch"=>2,"gestureActions"=>4,"pivotLayer"=>8,"modelToLayer"=>16,"bodies"=>32,"selectionIds"=>64,"config"=>128,_=>0};
            if let Some(sub)=self.gumball_sub {
                let DslValue::Object(members)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some((field,value))=members.get_mut(self.gumball_sub_field) else {let required=match sub {GumballSub::Actions=>15,GumballSub::Model=>3,GumballSub::Config=>15};if self.gumball_sub_seen!=required {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball_sub=None;self.gumball_sub_field=0;self.gumball_sub_seen=0;self.gumball_seen|=bit;self.gumball_field+=1;return Ok((Pending,progress));};
                let sub_bit=match (sub,field.as_str()){(GumballSub::Actions,"translate")=>1,(GumballSub::Actions,"rotate")=>2,(GumballSub::Actions,"scale")=>4,(GumballSub::Actions,"abort")=>8,(GumballSub::Model,"scale")=>1,(GumballSub::Model,"offset")=>2,(GumballSub::Config,"moveAxes")=>1,(GumballSub::Config,"rotate")=>2,(GumballSub::Config,"scaleAxes")=>4,(GumballSub::Config,"scaleUniform")=>8,_=>0};
                if sub_bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.gumball_sub_seen & sub_bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                let valid=match (sub,field.as_str(),value){
                    (GumballSub::Actions,"translate",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().translate=std::mem::take(v);true},
                    (GumballSub::Actions,"rotate",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().rotate=std::mem::take(v);true},
                    (GumballSub::Actions,"scale",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().scale=std::mem::take(v);true},
                    (GumballSub::Actions,"abort",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().abort=std::mem::take(v);true},
                    (GumballSub::Model,"scale",v)=>match optional_pair(v){Ok(Some(v))=>{meta.model_to_layer.as_mut().unwrap().scale=v;true},_=>false},
                    (GumballSub::Model,"offset",v)=>match optional_pair(v){Ok(Some(v))=>{meta.model_to_layer.as_mut().unwrap().offset=v;true},_=>false},
                    (GumballSub::Config,"moveAxes",DslValue::Bool(v))=>{meta.config.move_axes=*v;true},
                    (GumballSub::Config,"rotate",DslValue::Bool(v))=>{meta.config.rotate=*v;true},
                    (GumballSub::Config,"scaleAxes",DslValue::Bool(v))=>{meta.config.scale_axes=*v;true},
                    (GumballSub::Config,"scaleUniform",DslValue::Bool(v))=>{meta.config.scale_uniform=*v;true},_=>false};
                if !valid {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball_sub_seen|=sub_bit;self.gumball_sub_field+=1;return Ok((Pending,progress));
            }
            if let Some(vector)=self.gumball_vector {
                let DslValue::Array(items)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some(item)=items.get_mut(self.gumball_vector_index) else {self.gumball_vector=None;self.gumball_vector_index=0;self.gumball_seen|=bit;self.gumball_field+=1;return Ok((Pending,progress));};
                let valid=match (vector,item){(GumballVector::Ids,DslValue::String(v))=>{meta.selection_ids.push(std::mem::take(v));true},(GumballVector::Bodies,v)=>match rectangle(v){Ok(Some(v))=>{meta.bodies.push(v);true},_=>false},_=>false};
                if !valid {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball_vector_index+=1;return Ok((Pending,progress));
            }
            if bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.gumball_seen & bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            match (name.as_str(),value){
                ("active",DslValue::Bool(v))=>meta.active=*v,
                ("liveDispatch",DslValue::Bool(v))=>meta.live_dispatch=*v,
                ("pivotLayer",v)=>match optional_pair(v){Ok(Some(v))=>meta.pivot_layer=v,_=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}},
                ("gestureActions",DslValue::Null)|( "modelToLayer",DslValue::Null)=>{},
                ("gestureActions",DslValue::Object(_))=>{meta.gesture_actions=Some(GumballGestureActions{translate:String::new(),rotate:String::new(),scale:String::new(),abort:String::new()});self.gumball_sub=Some(GumballSub::Actions);return Ok((Pending,progress));},
                ("modelToLayer",DslValue::Object(_))=>{meta.model_to_layer=Some(ModelToLayer{scale:[0.0;2],offset:[0.0;2]});self.gumball_sub=Some(GumballSub::Model);return Ok((Pending,progress));},
                ("config",DslValue::Object(_))=>{self.gumball_sub=Some(GumballSub::Config);return Ok((Pending,progress));},
                ("selectionIds",DslValue::Array(items))=>match backing::<String>(items.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{meta.selection_ids=output;progress.retained_capacity_bytes=capacity;self.gumball_vector=Some(GumballVector::Ids);return Ok((Pending,progress));}},
                ("bodies",DslValue::Array(items))=>match backing::<[f64;4]>(items.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{meta.bodies=output;progress.retained_capacity_bytes=capacity;self.gumball_vector=Some(GumballVector::Bodies);return Ok((Pending,progress));}},
                _=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            }
            self.gumball_seen|=bit;self.gumball_field+=1;return Ok((Pending,progress));
        }
        if self.in_groups {
            let DslValue::Array(groups) = value else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            let Some(group) = groups.get_mut(self.group) else { self.in_groups = false; self.index += 1; self.seen |= 8; return Ok((Pending, progress)); };
            let DslValue::Object(members) = group else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            if !self.group_active { target.groups.push(CanvasGroup { id: String::new(), opacity: 0.0, blend_mode: String::new() }); self.group_active = true; return Ok((Pending, progress)); }
            let Some((name, value)) = members.get_mut(self.group_field) else {
                if self.group_seen != 7 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
                self.group += 1; self.group_field = 0; self.group_seen = 0; self.group_active = false; return Ok((Pending, progress));
            };
            let bit = match name.as_str() { "id" => 1, "opacity" => 2, "blendMode" => 4, _ => 0 };
            if bit == 0 { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
            if self.group_seen & bit != 0 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            let output = target.groups.last_mut().expect("funded group slot");
            let accepted = match (name.as_str(), value) {
                ("id", DslValue::String(value)) => { output.id = std::mem::take(value); true },
                ("blendMode", DslValue::String(value)) => { output.blend_mode = std::mem::take(value); true },
                ("opacity", DslValue::Number(value)) => { output.opacity = value.as_f64() as f32; true },
                _ => false,
            };
            if !accepted { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            self.group_seen |= bit; self.group_field += 1; return Ok((Pending, progress));
        }
        if self.in_segments {
            let segment_source=if self.clips { let DslValue::Array(clips)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};let Some(DslValue::Object(fields))=clips.get_mut(self.clip_index) else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};let Some((_,value))=fields.get_mut(self.clip_field) else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};value } else {value};
            let DslValue::Array(segments) = segment_source else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            let Some(segment) = segments.get_mut(self.segment) else { self.in_segments = false;self.segment=0; if self.clips {self.clip_seen|=1;self.clip_field+=1;} else {self.index += 1; self.seen |= 16;} return Ok((Pending, progress)); };
            let DslValue::Object(members) = segment else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            let output = if self.clips {&mut target.clip_paths.as_mut().expect("funded clip backing")[self.clip_index].segments} else {target.segments.as_mut().expect("funded segment backing")};
            if !self.segment_active { output.push(Default::default()); self.segment_active = true; return Ok((Pending, progress)); }
            let Some((name, value)) = members.get_mut(self.segment_field) else { self.segment += 1; self.segment_field = 0; self.segment_seen = 0; self.segment_active = false; return Ok((Pending, progress)); };
            let bit = match name.as_str() { "kind" => 1, "to" => 2, "ctrl" => 4, "ctrl1" => 8, "ctrl2" => 16, "rx" => 32, "ry" => 64, "rotation" => 128, "largeArc" => 256, "sweep" => 512, _ => 0 };
            if bit == 0 { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
            if self.segment_seen & bit != 0 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            let output = output.last_mut().expect("funded segment slot");
            let accepted = match (name.as_str(), value) {
                ("kind", DslValue::String(value)) => { output.kind = std::mem::take(value); true },
                ("to", value) => optional_pair(value).map(|value| output.to = value).is_ok(),
                ("ctrl", value) => optional_pair(value).map(|value| output.ctrl = value).is_ok(),
                ("ctrl1", value) => optional_pair(value).map(|value| output.ctrl1 = value).is_ok(),
                ("ctrl2", value) => optional_pair(value).map(|value| output.ctrl2 = value).is_ok(),
                ("rx", value) => optional_number(value).map(|value| output.rx = value).is_ok(),
                ("ry", value) => optional_number(value).map(|value| output.ry = value).is_ok(),
                ("rotation", value) => optional_number(value).map(|value| output.rotation = value).is_ok(),
                ("largeArc", value) => optional_bool(value).map(|value| output.large_arc = value).is_ok(),
                ("sweep", value) => optional_bool(value).map(|value| output.sweep = value).is_ok(),
                _ => false,
            };
            if !accepted { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            self.segment_seen |= bit; self.segment_field += 1; return Ok((Pending, progress));
        }
        if self.clips {
            let DslValue::Array(clips)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let Some(clip)=clips.get_mut(self.clip_index) else {self.clips=false;self.clip_index=0;self.index+=1;self.seen|=1073741824;return Ok((Pending,progress));};
            let DslValue::Object(fields)=clip else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let output=target.clip_paths.as_mut().expect("funded clip backing");
            if !self.clip_active {output.push(CanvasClipPathJson {segments:Vec::new(),fill_rule:None});self.clip_active=true;return Ok((Pending,progress));}
            let Some((name,value))=fields.get_mut(self.clip_field) else {if self.clip_seen & 1 == 0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.clip_index+=1;self.clip_field=0;self.clip_seen=0;self.clip_active=false;return Ok((Pending,progress));};
            let bit=match name.as_str(){"segments"=>1,"fillRule"=>2,_=>0};if bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.clip_seen & bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            match (name.as_str(),value) {
                ("segments",DslValue::Array(segments))=>match backing::<crate::canvas2d_paint::ScenePathSegment>(segments.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(segments,capacity)=>{output.last_mut().unwrap().segments=segments;progress.retained_capacity_bytes=capacity;self.in_segments=true;return Ok((Pending,progress));}},
                ("fillRule",value)=>match optional_string(value){Ok(value)=>output.last_mut().unwrap().fill_rule=value,Err(())=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}},
                _=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            }
            self.clip_seen|=bit;self.clip_field+=1;return Ok((Pending,progress));
        }
        if let Some(kind)=self.vector {
            let DslValue::Array(items)=value else { self.terminal=Some(Invalid);return Ok((Invalid,progress)); };
            let Some(item)=items.get(self.vector_index) else { self.vector=None;self.vector_index=0;self.index+=1;self.seen|=match kind {VectorKind::Points=>2097152,VectorKind::Seams=>4194304,VectorKind::Transform=>8388608,VectorKind::Polygons=>16777216};return Ok((Pending,progress)); };
            let accepted=match kind {
                VectorKind::Points=>match optional_pair(item){Ok(Some(value))=>{target.points.as_mut().expect("funded points").push(value);true},_=>false},
                VectorKind::Seams=>match item.as_u64().and_then(|n|u8::try_from(n).ok()){Some(value)=>{target.seams.as_mut().expect("funded seams").push(value);true},_=>false},
                VectorKind::Transform=>match item {DslValue::Number(n)=>{target.transform.as_mut().expect("funded transform").push(n.as_f64());true},_=>false},
                VectorKind::Polygons=>match polygon(item){Ok(value)=>{target.clip_polygons.as_mut().expect("funded polygons").push(value);true},_=>false},
            };
            if !accepted {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.vector_index+=1;return Ok((Pending,progress));
        }
        if let Some(kind)=self.nested {
            let DslValue::Object(members)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let Some((name,value))=members.get_mut(self.nested_field) else {
                if matches!(kind,NestedKind::Text) && self.nested_seen & 4 == 0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                self.nested=None;self.nested_field=0;self.nested_seen=0;self.index+=1;self.seen|=match kind {NestedKind::Image=>67108864,NestedKind::Text=>134217728,NestedKind::Stroke=>268435456,NestedKind::Fill=>536870912};return Ok((Pending,progress));
            };
            let bit=match (kind,name.as_str()) {(NestedKind::Image,"assetId")=>1,(NestedKind::Image,"src")=>2,(NestedKind::Image,"width")=>4,(NestedKind::Image,"height")=>8,(NestedKind::Text,"content")=>1,(NestedKind::Text,"size")=>2,(NestedKind::Text,"fontFamily")=>4,(NestedKind::Stroke,"color")=>1,(NestedKind::Stroke,"width")=>2,(NestedKind::Stroke,"dash")=>4,(NestedKind::Stroke,"dashOffset")=>8,(NestedKind::Stroke,"miterLimit")=>16,(NestedKind::Stroke,"cap")=>32,(NestedKind::Stroke,"join")=>64,(NestedKind::Stroke,"screenSpace")=>128,(NestedKind::Fill,"kind")=>1,(NestedKind::Fill,"color")=>2,(NestedKind::Fill,"x1")=>4,(NestedKind::Fill,"y1")=>8,(NestedKind::Fill,"x2")=>16,(NestedKind::Fill,"y2")=>32,(NestedKind::Fill,"cx")=>64,(NestedKind::Fill,"cy")=>128,(NestedKind::Fill,"r")=>256,(NestedKind::Fill,"stops")=>512,_=>0};
            if self.stops {
                let DslValue::Array(items)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some(item)=items.get_mut(self.stop_index) else {self.stops=false;self.stop_index=0;self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));};
                let DslValue::Object(fields)=item else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let fill=target.fill.as_mut().expect("funded fill");
                if !self.stop_active {fill.stops.push(Default::default());self.stop_active=true;return Ok((Pending,progress));}
                let Some((stop_name,stop_value))=fields.get_mut(self.stop_field) else {self.stop_index+=1;self.stop_field=0;self.stop_seen=0;self.stop_active=false;return Ok((Pending,progress));};
                let stop_bit=match stop_name.as_str(){"offset"=>1,"color"=>2,_=>0};
                if let Some(NestedVector::StopColor)=self.nested_vector {
                    let DslValue::Array(values)=stop_value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                    let Some(item)=values.get(self.nested_vector_index) else {self.nested_vector=None;self.nested_vector_index=0;self.stop_seen|=stop_bit;self.stop_field+=1;return Ok((Pending,progress));};
                    let DslValue::Number(n)=item else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};fill.stops.last_mut().unwrap().color.as_mut().unwrap().push(n.as_f64());self.nested_vector_index+=1;return Ok((Pending,progress));
                }
                if stop_bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.stop_seen & stop_bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                match (stop_name.as_str(),stop_value) {
                    ("offset",DslValue::Number(n))=>fill.stops.last_mut().unwrap().offset=n.as_f64(),
                    ("color",DslValue::Null)=>{},
                    ("color",DslValue::Array(values))=>match backing::<f64>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{fill.stops.last_mut().unwrap().color=Some(output);progress.retained_capacity_bytes=capacity;self.nested_vector=Some(NestedVector::StopColor);return Ok((Pending,progress));}},
                    _=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                }
                self.stop_seen|=stop_bit;self.stop_field+=1;return Ok((Pending,progress));
            }
            if let Some(vector)=self.nested_vector {
                let DslValue::Array(items)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some(item)=items.get(self.nested_vector_index) else {self.nested_vector=None;self.nested_vector_index=0;self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));};
                let DslValue::Number(number)=item else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                match vector {NestedVector::StrokeColor=>target.stroke.as_mut().unwrap().color.as_mut().unwrap().push(number.as_f64()),NestedVector::StrokeDash=>target.stroke.as_mut().unwrap().dash.as_mut().unwrap().push(number.as_f64()),NestedVector::FillColor=>target.fill.as_mut().unwrap().color.as_mut().unwrap().push(number.as_f64()),NestedVector::StopColor=>unreachable!()}self.nested_vector_index+=1;return Ok((Pending,progress));
            }
            if bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.nested_seen & bit != 0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            if matches!((kind,name.as_str()),(NestedKind::Stroke,"color"|"dash")|(NestedKind::Fill,"color")) {
                match value {DslValue::Null=>{},DslValue::Array(values)=>{match backing::<f64>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{let vector=match (kind,name.as_str()){(NestedKind::Stroke,"color")=>{target.stroke.as_mut().unwrap().color=Some(output);NestedVector::StrokeColor},(NestedKind::Stroke,_)=>{target.stroke.as_mut().unwrap().dash=Some(output);NestedVector::StrokeDash},_=>{target.fill.as_mut().unwrap().color=Some(output);NestedVector::FillColor}};progress.retained_capacity_bytes=capacity;self.nested_vector=Some(vector);return Ok((Pending,progress));}}},_=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}}
                self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));
            }
            if matches!((kind,name.as_str()),(NestedKind::Fill,"stops")) {
                let DslValue::Array(values)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                match backing::<CanvasGradientStopJson>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{target.fill.as_mut().unwrap().stops=output;progress.retained_capacity_bytes=capacity;self.stops=true;return Ok((Pending,progress));}}
            }
            let valid=match (kind,name.as_str(),value) {
                (NestedKind::Image,"assetId",value)=>optional_string(value).map(|v|target.image.as_mut().unwrap().asset_id=v).is_ok(),
                (NestedKind::Image,"src",value)=>optional_string(value).map(|v|target.image.as_mut().unwrap().src=v).is_ok(),
                (NestedKind::Image,"width",value)=>optional_number(value).map(|v|target.image.as_mut().unwrap().width=v).is_ok(),
                (NestedKind::Image,"height",value)=>optional_number(value).map(|v|target.image.as_mut().unwrap().height=v).is_ok(),
                (NestedKind::Text,"content",value)=>optional_string(value).map(|v|target.text.as_mut().unwrap().content=v).is_ok(),
                (NestedKind::Text,"size",value)=>optional_number(value).map(|v|target.text.as_mut().unwrap().size=v).is_ok(),
                (NestedKind::Text,"fontFamily",DslValue::String(value))=>match TextFace::from_catalog_family(value) {Some(face)=>{target.text.as_mut().unwrap().font_family=face;true},None=>false},
                (NestedKind::Stroke,"width",value)=>optional_number(value).map(|v|target.stroke.as_mut().unwrap().width=v).is_ok(),
                (NestedKind::Stroke,"dashOffset",value)=>optional_number(value).map(|v|target.stroke.as_mut().unwrap().dash_offset=v).is_ok(),
                (NestedKind::Stroke,"miterLimit",value)=>optional_number(value).map(|v|target.stroke.as_mut().unwrap().miter_limit=v).is_ok(),
                (NestedKind::Stroke,"cap",value)=>optional_string(value).map(|v|target.stroke.as_mut().unwrap().cap=v).is_ok(),
                (NestedKind::Stroke,"join",value)=>optional_string(value).map(|v|target.stroke.as_mut().unwrap().join=v).is_ok(),
                (NestedKind::Stroke,"screenSpace",DslValue::Bool(value))=>{target.stroke.as_mut().unwrap().screen_space=*value;true},
                (NestedKind::Fill,"kind",value)=>optional_string(value).map(|v|target.fill.as_mut().unwrap().kind=v).is_ok(),
                (NestedKind::Fill,"x1",DslValue::Number(n))=>{target.fill.as_mut().unwrap().x1=n.as_f64();true},
                (NestedKind::Fill,"y1",DslValue::Number(n))=>{target.fill.as_mut().unwrap().y1=n.as_f64();true},
                (NestedKind::Fill,"x2",DslValue::Number(n))=>{target.fill.as_mut().unwrap().x2=n.as_f64();true},
                (NestedKind::Fill,"y2",DslValue::Number(n))=>{target.fill.as_mut().unwrap().y2=n.as_f64();true},
                (NestedKind::Fill,"cx",DslValue::Number(n))=>{target.fill.as_mut().unwrap().cx=n.as_f64();true},
                (NestedKind::Fill,"cy",DslValue::Number(n))=>{target.fill.as_mut().unwrap().cy=n.as_f64();true},
                (NestedKind::Fill,"r",DslValue::Number(n))=>{target.fill.as_mut().unwrap().r=n.as_f64();true},
                _=>false,
            };
            if !valid {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));
        }
        let bit = match key.as_str() { "kind" => 1, "id" => 2, "visible" => 4, "groups" => 8, "segments" => 16, "name" => 32, "x" => 64, "y" => 128, "width" => 256, "height" => 512, "x0" => 1024, "y0" => 2048, "x1" => 4096, "y1" => 8192, "dataUrl" => 16384, "role" => 32768, "utility" => 65536, "opacity" => 131072, "blendMode" => 262144, "selected" => 524288, "fillRule" => 1048576, "points"=>2097152,"seams"=>4194304,"transform"=>8388608,"clipPolygons"=>16777216,"clipRect"=>33554432,"image"=>67108864,"text"=>134217728,"stroke"=>268435456,"fill"=>536870912,"clipPaths"=>1073741824,"gumball"=>2147483648, _ => 0 };
        if bit != 0 && self.seen & bit != 0 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
        let result = if key.len() > 12 { Unsupported } else { match (key.as_str(), value) {
            ("kind", DslValue::String(value)) if target.kind.capacity() == 0 => { target.kind = std::mem::take(value); Pending },
            ("id", DslValue::String(value)) if target.id.capacity() == 0 => { target.id = std::mem::take(value); Pending },
            ("name", DslValue::String(value)) if target.name.capacity() == 0 => { target.name = std::mem::take(value); Pending },
            ("x", DslValue::Number(value)) => { target.x = value.as_f64(); Pending },
            ("y", DslValue::Number(value)) => { target.y = value.as_f64(); Pending },
            ("width", DslValue::Number(value)) => { target.width = value.as_f64(); Pending },
            ("height", DslValue::Number(value)) => { target.height = value.as_f64(); Pending },
            ("x0", value) => if let Ok(value)=optional_number(value) { target.x0=value; Pending } else { Invalid },
            ("y0", value) => if let Ok(value)=optional_number(value) { target.y0=value; Pending } else { Invalid },
            ("x1", value) => if let Ok(value)=optional_number(value) { target.x1=value; Pending } else { Invalid },
            ("y1", value) => if let Ok(value)=optional_number(value) { target.y1=value; Pending } else { Invalid },
            ("dataUrl", value) if target.data_url.is_none() => if let Ok(value)=optional_string(value) { target.data_url=value; Pending } else { Invalid },
            ("role", value) if target.role.is_none() => if let Ok(value)=optional_string(value) { target.role=value; Pending } else { Invalid },
            ("utility", value) if target.utility.is_none() => if let Ok(value)=optional_string(value) { target.utility=value; Pending } else { Invalid },
            ("blendMode", value) if target.blend_mode.is_none() => if let Ok(value)=optional_string(value) { target.blend_mode=value; Pending } else { Invalid },
            ("fillRule", value) if target.fill_rule.is_none() => if let Ok(value)=optional_string(value) { target.fill_rule=value; Pending } else { Invalid },
            ("opacity", value) => if let Ok(value)=optional_number(value) { target.opacity=value.map(|value|value as f32); Pending } else { Invalid },
            ("selected", value) => if let Ok(value)=optional_bool(value) { target.selected=value; Pending } else { Invalid },
            ("clipRect", value) => if let Ok(value)=rectangle(value) { target.clip_rect=value; Pending } else { Invalid },
            ("gumball",DslValue::Null)=>Pending,
            ("gumball",DslValue::Object(_)) if matches!(target.gumball,CanvasGumballValue::Absent)=>{target.gumball=CanvasGumballValue::Valid(GumballMeta{active:false,live_dispatch:false,gesture_actions:None,pivot_layer:[0.0;2],model_to_layer:None,bodies:Vec::new(),selection_ids:Vec::new(),config:GumballConfig{move_axes:false,rotate:false,scale_axes:false,scale_uniform:false}});self.gumball=true;return Ok((Pending,progress));},
            ("clipPaths",DslValue::Null)=>Pending,
            ("clipPaths",DslValue::Array(values)) if target.clip_paths.is_none()=>match backing::<CanvasClipPathJson>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>Unsupported,Backing::Ready(output,capacity)=>{target.clip_paths=Some(output);progress.retained_capacity_bytes=capacity;self.clips=true;return Ok((Pending,progress));}},
            ("image" | "text" | "stroke" | "fill", DslValue::Null) => Pending,
            ("image", DslValue::Object(_)) if target.image.is_none() => {target.image=Some(Default::default());self.nested=Some(NestedKind::Image);return Ok((Pending,progress));},
            ("text", DslValue::Object(_)) if target.text.is_none() => {target.text=Some(Default::default());self.nested=Some(NestedKind::Text);return Ok((Pending,progress));},
            ("stroke", DslValue::Object(_)) if target.stroke.is_none() => {target.stroke=Some(Default::default());self.nested=Some(NestedKind::Stroke);return Ok((Pending,progress));},
            ("fill", DslValue::Object(_)) if target.fill.is_none() => {target.fill=Some(Default::default());self.nested=Some(NestedKind::Fill);return Ok((Pending,progress));},
            ("points" | "seams" | "transform" | "clipPolygons", DslValue::Null) => Pending,
            ("points" | "seams" | "transform" | "clipPolygons", DslValue::Array(values)) => {
                macro_rules! reserve { ($field:expr,$kind:expr,$ty:ty) => {{ if $field.is_some(){Invalid}else{match backing::<$ty>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>Unsupported,Backing::Ready(output,capacity)=>{$field=Some(output);progress.retained_capacity_bytes=capacity;self.vector=Some($kind);return Ok((Pending,progress));}}}}}; }
                match key.as_str(){"points"=>reserve!(target.points,VectorKind::Points,[f64;2]),"seams"=>reserve!(target.seams,VectorKind::Seams,u8),"transform"=>reserve!(target.transform,VectorKind::Transform,f64),_=>reserve!(target.clip_polygons,VectorKind::Polygons,[[f64;2];4])}
            },
            ("visible", DslValue::Bool(value)) => { target.visible = Some(*value); Pending },
            ("visible", DslValue::Null) => { target.visible = None; Pending },
            ("groups", DslValue::Array(values)) if target.groups.capacity() == 0 && values.len() <= 4 => {
                if !values.is_empty() {
                    let layout = std::alloc::Layout::array::<CanvasGroup>(values.len()).expect("bounded group count");
                    if grant.maximum_capacity_bytes < layout.size() || effect.actual().is_some() { return Ok((Pending, Default::default())); }
                    let pointer = unsafe { std::alloc::alloc(layout) }.cast::<CanvasGroup>();
                    *effect.actual() = Some(if pointer.is_null() { 0 } else { layout.size() });
                    if pointer.is_null() { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
                    target.groups = unsafe { Vec::from_raw_parts(pointer, 0, values.len()) };
                    progress.retained_capacity_bytes = layout.size();
                }
                self.in_groups = true; return Ok((Pending, progress));
            },
            ("groups", DslValue::Array(_)) => Unsupported,
            ("segments", DslValue::Array(values)) if target.segments.is_none() => {
                let mut output = Vec::new();
                if !values.is_empty() {
                    let Ok(layout) = std::alloc::Layout::array::<crate::canvas2d_paint::ScenePathSegment>(values.len()) else { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); };
                    if grant.maximum_capacity_bytes < layout.size() || effect.actual().is_some() { return Ok((Pending, Default::default())); }
                    let pointer = unsafe { std::alloc::alloc(layout) }.cast::<crate::canvas2d_paint::ScenePathSegment>();
                    *effect.actual() = Some(if pointer.is_null() { 0 } else { layout.size() });
                    if pointer.is_null() { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
                    output = unsafe { Vec::from_raw_parts(pointer, 0, values.len()) };
                    progress.retained_capacity_bytes = layout.size();
                }
                target.segments = Some(output); self.in_segments = true; return Ok((Pending, progress));
            },
            ("segments", DslValue::Array(_)) => Invalid,
            ("segments", DslValue::Null) if target.segments.is_none() => Pending,
            ("kind" | "id" | "name" | "x" | "y" | "width" | "height" | "dataUrl" | "role" | "utility" | "visible" | "blendMode" | "fillRule" | "groups" | "segments" | "points" | "seams" | "transform" | "clipPolygons" | "clipPaths" | "image" | "text" | "stroke" | "fill" | "gumball", _) => Invalid,
            _ => Unsupported,
        }};
        if result == Pending { self.index += 1; self.seen |= bit; } else { self.terminal = Some(result); }
        Ok((result, progress))
    }
}

}
pub use bounded_layer_projection::{CanvasLayerProjection, CanvasLayerProjectionStep};
