//! 🖱️ Canvas gestures, input kit and chrome: the canvas click and gesture records, the scene input kit and row transfer, the chrome labels, the engine hosts, the table accessibility cells and the tiled map retirement. See [`super`].

use super::*;

//#region SceneRuntime
#[derive(Clone, Copy, Debug)]
pub struct CanvasClick {
    pub x: f32,
    pub y: f32,
    pub button: i16,
    pub at_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasGestureKind {
    Document,
    Pan,
    Pinch,
    Pick,
}

/// ✊️ A picked target and its original world position for one one-shot canvas drag.
#[derive(Clone, Debug)]
pub struct CanvasPickDrag { pub action: String, pub ids: Vec<String>, pub from_x: f32, pub from_y: f32, pub pointer_x: f32, pub pointer_y: f32 }

#[derive(Clone, Debug)]
pub struct CanvasGesture {
    pub pointer_id: ui_render::PointerId,
    pub kind: CanvasGestureKind,
    pub window_id: String,
    pub document_generation: u64,
    pub host_id: String,
    pub surface_id: String,
    pub controller_id: String,
    pub rect: Rect,
    pub viewport: Viewport,
    pub last_x: f32,
    pub last_y: f32,
    pub button: i16,
    pub pen: bool,
    pub cancellation_requested: bool,
    pub pick_modified: bool,
    pub pick_drag: Option<CanvasPickDrag>,
}

pub struct CanvasGestureSlots {
    pub slots: Box<[Option<CanvasGesture>; crate::element_contracts::SCENE_POINTER_OWNER_CAPACITY]>,
}

impl Default for CanvasGestureSlots {
    fn default() -> Self {
        Self { slots: Box::new(std::array::from_fn(|_| None)) }
    }
}

impl CanvasGestureSlots {
    pub fn get(&self, pointer_id: ui_render::PointerId) -> Option<&CanvasGesture> {
        self.slots.iter().flatten().find(|gesture| gesture.pointer_id == pointer_id)
    }

    pub fn get_mut(&mut self, pointer_id: ui_render::PointerId) -> Option<&mut CanvasGesture> {
        self.slots.iter_mut().flatten().find(|gesture| gesture.pointer_id == pointer_id)
    }

    pub fn has_capacity_for(&self, pointer_id: ui_render::PointerId) -> bool {
        self.get(pointer_id).is_some() || self.slots.iter().any(Option::is_none)
    }

    pub fn insert(&mut self, gesture: CanvasGesture) -> bool {
        let index = self.slots.iter().position(|slot| slot.as_ref().is_some_and(|active| active.pointer_id == gesture.pointer_id)).or_else(|| self.slots.iter().position(Option::is_none));
        let Some(index) = index else { return false };
        self.slots[index] = Some(gesture);
        true
    }

    pub fn take(&mut self, pointer_id: ui_render::PointerId) -> Option<CanvasGesture> {
        self.slots.iter_mut().find(|slot| slot.as_ref().is_some_and(|gesture| gesture.pointer_id == pointer_id)).and_then(Option::take)
    }
}
//#endregion SceneRuntime

#[derive(Clone, Debug)]
pub struct CanvasCatalogueHover {
    pub window_id: String,
    pub document_generation: u64,
    pub host_id: String,
    pub surface_id: String,
    pub controller_id: String,
    pub last_x: f32,
    pub last_y: f32,
    pub last_dispatch_ms: f64,
    pub cancellation_requested: bool,
}

//#region ⌨️SceneInputKit
//#region SceneInput
pub const MAP_MARQUEE_THRESHOLD_PX: f32 = 6.0;

/// 📏️ The width of a canvas ruler strip in logical pixels; twin of `CANVAS_RULER_THICKNESS_PX`.
pub const CANVAS_RULER_THICKNESS_PX: f64 = 20.0;

/// 📏️ Whether the meta record of the canvas asks for rulers along its top and left edges.
pub fn canvas_shows_rulers(scene: &UiComponentSceneNode) -> bool {
    scene.canvas_2d.as_ref().is_some_and(|canvas| semio_ui_retained_tree::canvas_content::canvas_meta_layers(canvas).first().is_some_and(|meta| meta["rulers"] == true))
}

/// 📏️ The guide axis a press on a ruler strip pulls out at the surface point `(x, y)`: the twin of `canvasRulerAtV1`; fixture: `📐️Canvas2dHost/🧪️tests/📏️rulers/🔣️.json`.
pub fn canvas_ruler_at(x: f64, y: f64, top: f64, left: f64) -> Option<&'static str> {
    let (top, left, size) = (top.max(0.0), left.max(0.0), CANVAS_RULER_THICKNESS_PX);
    let on_top = y >= top && y < top + size;
    let on_left = x >= left && x < left + size;
    if on_top && x >= left + size {
        return Some("horizontal");
    }
    (on_left && y >= top + size).then_some("vertical")
}

pub fn canvas_active_utility(scene: &UiComponentSceneNode) -> Option<String> {
    semio_ui_retained_tree::canvas_content::canvas_meta_layers(scene.canvas_2d.as_ref()?).first()?["utility"].as_str().map(str::to_owned)
}

thread_local! {
    static CANVAS_HOVER_WANTED: std::cell::RefCell<Option<((usize, usize), bool)>> = const { std::cell::RefCell::new(None) };
    static CANVAS_SCROLLED_AT: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NEG_INFINITY) };
}

#[derive(Deserialize)]
struct CanvasHoverMeta {
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    utility: Option<String>,
    #[serde(default)]
    hover: Option<bool>,
    #[serde(default)]
    gesture: Option<bool>,
}

/// 💤️ Whether a move with nothing pressed reaches the app, as the React host decides it: no `hover: false` on the meta
/// layer, a running gesture, or an armed utility.
pub fn canvas_wants_hover(scene: &UiComponentSceneNode) -> bool {
    let Some(canvas) = scene.canvas_2d.as_ref() else { return false };
    let meta = semio_ui_retained_tree::canvas_content::canvas_meta_layers(canvas).into_iter().next().and_then(|meta| serde_json::from_value::<CanvasHoverMeta>(meta).ok());
    let overlay = canvas.overlay_layers_json.as_deref().unwrap_or_default();
    let key = (canvas.layers_json.as_ptr() as usize, canvas.layers_json.len() + overlay.len());
    let wanted = meta.is_none_or(|meta| meta.hover != Some(false) || meta.gesture == Some(true) || !meta.utility.as_deref().unwrap_or("select").starts_with("select"));
    CANVAS_HOVER_WANTED.with(|cell| *cell.borrow_mut() = Some((key, wanted)));
    wanted
}

/// 🎡️ What one wheel event does to a 2d canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CanvasWheelIntent {
    Notch { delta_y: f32 },
    Pinch { factor: f32 },
    Pan { dx: f32, dy: f32 },
}

pub const CANVAS_WHEEL_NOTCH_PX: f32 = 40.0;
pub const CANVAS_WHEEL_SCROLL_HOLD_MS: f64 = 160.0;

/// 🖐️ The twin of React's `canvasWheelIntentV1` for pixel deltas: a fine ctrl/meta delta is a pinch, a fine or
/// two-axis delta (or one that follows a scroll) pans, and anything else zooms one step.
pub fn canvas_wheel_intent(delta_x: f32, delta_y: f32, command: bool, shift: bool, scrolling: bool) -> CanvasWheelIntent {
    let fine = delta_y.abs() < CANVAS_WHEEL_NOTCH_PX;
    if command {
        return if fine { CanvasWheelIntent::Pinch { factor: (-delta_y / 100.0).exp() } } else { CanvasWheelIntent::Notch { delta_y } };
    }
    if shift {
        return CanvasWheelIntent::Pan { dx: if delta_x == 0.0 { delta_y } else { delta_x }, dy: if delta_x == 0.0 { 0.0 } else { delta_y } };
    }
    if scrolling || delta_x != 0.0 || fine || delta_y.fract() != 0.0 {
        return CanvasWheelIntent::Pan { dx: delta_x, dy: delta_y };
    }
    CanvasWheelIntent::Notch { delta_y }
}

/// 🎡️ The intent of a wheel event at `now_ms`, remembering a scroll so a fast swipe stays a pan.
pub fn canvas_wheel_intent_at(now_ms: f64, delta_x: f32, delta_y: f32, command: bool, shift: bool) -> CanvasWheelIntent {
    let intent = canvas_wheel_intent(delta_x, delta_y, command, shift, now_ms - CANVAS_SCROLLED_AT.get() < CANVAS_WHEEL_SCROLL_HOLD_MS);
    if matches!(intent, CanvasWheelIntent::Pan { .. }) {
        CANVAS_SCROLLED_AT.set(now_ms);
    }
    intent
}

pub use semio_renderer_wgpu_contracts::{canvas_space_held, set_canvas_space_held};

thread_local! {
    static CANVAS_PEN_PRESSURE: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// 🖊️ Records the pen pressure of the pointer event being routed; `None` for every other pointer and for a lifted pen.
pub fn set_canvas_pen_pressure(pressure: Option<f32>) {
    CANVAS_PEN_PRESSURE.set(pressure.filter(|value| *value > 0.0));
}

/// ✋️ How long after the pen lifts a new finger contact on a canvas still counts as the resting palm.
pub const CANVAS_PALM_PEN_GRACE_MS: f64 = 400.0;

thread_local! {
    static CANVAS_PEN_LIFTED_MS: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

/// ✋️ Whether a canvas button event is a resting palm: a finger going down within the grace time after the pen lifted.
/// Pen events keep the time; a release is never rejected. The twin of React's `PalmGuard`.
pub fn canvas_palm_rejects(pen: bool, touch: bool, down: bool, now_ms: f64) -> bool {
    if pen {
        CANVAS_PEN_LIFTED_MS.set((!down).then_some(now_ms));
    }
    touch && down && CANVAS_PEN_LIFTED_MS.get().is_some_and(|lifted| now_ms - lifted < CANVAS_PALM_PEN_GRACE_MS)
}

thread_local! {
    static CANVAS_POINTER_TYPE: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// 👆️ Records the kind of the pointer the next canvas commands come from, `None` for a mouse.
pub fn set_canvas_pointer_type(kind: Option<&'static str>) {
    CANVAS_POINTER_TYPE.set(kind);
}

/// 👆️ The pointer kind a 2d canvas pointer command carries.
pub fn canvas_pointer_type() -> Option<&'static str> {
    CANVAS_POINTER_TYPE.get()
}

/// 🖊️ The pen pressure a 2d canvas pointer command carries.
pub fn canvas_pen_pressure() -> Option<f32> {
    CANVAS_PEN_PRESSURE.get()
}

/// 🫥️ Marks every running canvas gesture for cancellation: the host window lost focus.
pub fn request_all_canvas_pointer_gesture_cancels() {
    CANVAS_GESTURE.with(|cell| cell.borrow_mut().slots.iter_mut().flatten().for_each(|active| active.cancellation_requested = true));
    CANVAS_CATALOGUE_HOVER.with(|cell| {
        if let Some(active) = cell.borrow_mut().as_mut() {
            active.cancellation_requested = true;
        }
    });
}

pub fn request_canvas_pointer_gesture_cancel_for_host(host_id: &str) {
    request_cancel(|_, host, _| host == host_id);
    request_canvas_gesture_cancels(|_, host, _| host == host_id);
}

/// 🪟️ Cancels gestures only on the canvas whose retained component earned the hold.
pub fn request_canvas_pointer_gesture_cancel_for_component(target: &semio_renderer_wgpu_contracts::ScenePointerTarget) {
    request_cancel(|window, host, _| window == target.window_id && host == target.host_id);
    request_canvas_gesture_cancels(|window, host, surface| window == target.window_id && host == target.host_id && surface == target.surface_id);
}

fn request_canvas_gesture_cancels(matches: impl Fn(&str, &str, &str) -> bool) {
    CANVAS_GESTURE.with(|cell| {
        for active in cell.borrow_mut().slots.iter_mut().flatten().filter(|active| matches(&active.window_id, &active.host_id, &active.surface_id)) {
            active.cancellation_requested = true;
        }
    });
    CANVAS_CATALOGUE_HOVER.with(|cell| {
        if let Some(active) = cell.borrow_mut().as_mut().filter(|active| matches(&active.window_id, &active.host_id, &active.surface_id)) {
            active.cancellation_requested = true;
        }
    });
}

pub fn write_scene_action_batch(input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>, actions: &[ActionDescriptor], commit: impl FnOnce()) -> Result<(), semio_ui_action::BoundedActionFault> {
    let bytes = actions.iter().try_fold(0usize, |sum, action| sum.checked_add(scene_action_bytes(action)?).ok_or(semio_ui_action::BoundedActionFault::ByteCredits))?;
    let mut batch = input.reserve_actions(actions.len(), bytes)?;
    for action in actions {
        write_scene_action_to_batch(&mut batch, action, scene_action_bytes(action)?)?;
    }
    batch.publish_with(commit)
}
//#endregion SceneInput

//#region SceneRowTransfer
/// 🧩️ `PALETTE_DRAG_MIME` in `🧩️BlockListHost/🟦️.tsx:41` — the block-kind mime its palette rows set
/// and its step cards read back.
pub const BLOCK_LIST_PALETTE_DRAG_MIME: &str = "application/x-semio-block-list-block-kind";

pub struct SceneListTransferStart {
    pub source: SceneListTransferSource,
    pub rect: Rect,
}

pub struct SceneListTransferRelease {
    pub suppress_click: bool,
    pub action: Option<ActionDescriptor>,
}

/// ⌨️🖱️ The modifier set a scene press carries, as `UiEvent`'s pointer variants deliver it. Kept as
/// this module's own tiny `Copy` type rather than threading `ui_wgpu::wgpu::EventModifiers` through
/// every hit signature, so the merge-mode policy below has ONE home.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
    /// 🖱️ DOM `MouseEvent.detail` of the press a release belongs to (2 is a double click); `0` when unknown.
    pub click_count: u32,
}

impl From<semio_ui_wgpu_events::EventModifiers> for SceneModifiers {
    fn from(modifiers: semio_ui_wgpu_events::EventModifiers) -> Self {
        Self { shift: modifiers.shift, ctrl: modifiers.ctrl, alt: modifiers.alt, meta: modifiers.meta, click_count: 0 }
    }
}

impl SceneModifiers {
    /// 🍎️ The platform-neutral "add to the selection" key — `event.metaKey || event.ctrlKey`, exactly
    /// as `VirtualFileSystem`'s own row handler folds it (`⚙️VirtualFileSystem/🟦️.tsx:520`).
    pub fn additive(self) -> bool {
        self.ctrl || self.meta
    }

    /// 🎯️ The wgpu twin of `interactionMergeFromModifiers` (`🖱️ui/🎯️targets/⚛️react/🟦️.tsx:945`) — the ONE
    /// click-select modifier→merge policy every surface routes through. Priority is shift, then
    /// ctrl/meta, then alt, so a chord holding more than one picks the first that matches and shift
    /// always wins a range pick. Distinct from `paint2d_merge_mode`'s marquee-drag policy, which never
    /// produces `range` because a drag has no ordered topology to range over.
    pub fn interaction_merge(self) -> &'static str {
        if self.shift {
            "range"
        } else if self.additive() {
            "invertive"
        } else if self.alt {
            "subtractive"
        } else {
            "replace"
        }
    }
}

pub struct SceneListHit {
    pub control_id: String,
    pub action: Option<ActionDescriptor>,
    /// 📁️ Set when the press landed on a virtual-file-system row's own expand/collapse chevron,
    /// which mutates renderer-local expansion state instead of dispatching a program action.
    pub toggle_expanded: Option<String>,
}

impl SceneListHit {
    pub fn row(control_id: String, action: Option<ActionDescriptor>) -> Self {
        Self { control_id, action, toggle_expanded: None }
    }
}
//#endregion SceneRowTransfer
//#endregion ⌨️SceneInputKit

//#region 🎨️SceneRenderKit
//#region RenderEntry
/// 🦴️ A surface whose payload has not arrived: the same two muted pulse blocks React's `elementSkeleton` shows for a busy node, motionless like `motion-reduce:animate-none`, so no developer-facing English ever stands in for content.
pub fn render_placeholder(bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>) {
    let theme = ctx.theme;
    let fill = theme.text_muted.with_alpha(0.2);
    let (x, width, line) = (bounds.x + theme.padding_standard, (bounds.w - theme.padding_standard * 2.0).max(0.0), theme.font_size_body);
    ctx.draw.push_rounded([x, bounds.y + theme.padding_standard, width, line], fill, theme.border_radius);
    ctx.draw.push_rounded([x, bounds.y + theme.padding_standard + line + theme.gap_standard, width * 0.8, line], fill, theme.border_radius);
}

/// 🎞️ Advances one retained scene identifier scalar or one pre-admitted chrome output item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VirtualFileSystemChromeLabels {
    pub name: &'static str,
    pub no_file_system_nodes: &'static str,
    pub expand: &'static str,
    pub collapse: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockListChromeLabels {
    pub steps: &'static str,
    pub add_step: &'static str,
    pub delete: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconRenderChromeLabels {
    pub empty_scene: &'static str,
    pub rendering: &'static str,
    pub failed: &'static str,
}

/// 📊️ The table surface's empty-body text: React's `ui.common.noData`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableChromeLabels {
    pub no_data: &'static str,
    /// 🔽️ ⋯ `ui.contextMenu.more`: the name of every row's menu trigger.
    pub row_menu: &'static str,
}

/// 🩹️ The tiled map's given-up notice: React's `ui.host.canvasUnavailable` and `ui.common.retry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapChromeLabels {
    pub canvas_unavailable: &'static str,
    pub retry: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneChromeLabels {
    pub virtual_file_system: VirtualFileSystemChromeLabels,
    pub block_list: BlockListChromeLabels,
    pub icon_render: IconRenderChromeLabels,
    pub table: TableChromeLabels,
    pub map: MapChromeLabels,
    /// 🌍️ Whether the labels are the German bundle; the world surface writes its annotation and legend text in the same language.
    pub german: bool,
    /// 🧭️ The reading direction of the label language; it mirrors inline chrome as `dir` does in React.
    pub inline: ui_contract::FlowInline,
}

impl SceneChromeLabels {
    pub const fn english() -> Self {
        Self {
            german: false,
            inline: ui_contract::FlowInline::Ltr,
            virtual_file_system: VirtualFileSystemChromeLabels { name: "Name", no_file_system_nodes: "No file system nodes", expand: "Expand", collapse: "Collapse" },
            block_list: BlockListChromeLabels { steps: "Steps", add_step: "Add Step", delete: "Delete" },
            icon_render: IconRenderChromeLabels { empty_scene: "No scene", rendering: "Rendering…", failed: "Icon rendering failed" },
            table: TableChromeLabels { no_data: "No data", row_menu: "More" },
            map: MapChromeLabels { canvas_unavailable: "Canvas unavailable", retry: "Retry" },
        }
    }
}

/// 🧩️ The per-frame engine state the retained scene paint needs beyond its own draw list: the shell's
/// `World3dState` map (a `World3d` surface's host, addressed there by every pick/asset/authority
/// ladder) and this frame's `World3dBuildContext` (built in `FrameBuildPhase::WorldResources`, drained
/// again in `FrameBuildPhase::WorldTransfer`). Borrowed for exactly one chrome walk and never stored —
/// the same reason `Ui::frame` takes its `SceneHost` as a parameter rather than owning one.
pub struct SceneEngineHosts<'a> {
    pub chrome_labels: SceneChromeLabels,
    pub world3d_states: &'a mut AdmittedSurfaceMap<infinite_world::world::World3dState>,
    pub world_resources: &'a mut infinite_world::world::World3dBuildContext,
    /// 🪟️ The window instance whose body this walk is painting — the retention authority every
    /// attached engine surface is recorded against, so the shell can keep a surface alive through
    /// frames its window did not repaint. See
    /// `🧑‍🎨engine/🧫️fixtures/🧲️engine-surface-retention/🔣️.json`.
    pub window_id: &'a str,
}
//#endregion RenderEntry
//#endregion 🎨️SceneRenderKit

//#region 🧮️TableAccessibilityKit
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableStepperFocusTarget {
    pub row_id: String,
    pub column_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableEditableTextFocusTarget {
    pub row_id: String,
    pub column_id: String,
    pub value: String,
}

impl TableEditableTextFocusTarget {
    pub fn control_id(&self, host_id: &str) -> String {
        format!("{host_id}.row.{}.{}.editable", self.row_id, self.column_id)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableStepperAccessibilityCell {
    pub key: String,
    pub label: String,
    pub target: TableStepperFocusTarget,
    pub rect: Rect,
    pub min: f64,
    pub max: f64,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableEditableTextAccessibilityCell {
    pub key: String,
    pub label: String,
    pub target: TableEditableTextFocusTarget,
    pub rect: Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableButtonAccessibilityCell {
    pub key: String,
    pub label: String,
    pub row_id: String,
    pub column_id: String,
    pub button_index: usize,
    pub rect: Rect,
    pub action: ActionDescriptor,
}
//#endregion 🧮️TableAccessibilityKit

//#region 🧭️TiledMapRetirement
pub fn retire_tiled_map_scene_identity(owner: &crate::element_contracts::ScenePointerTarget) -> bool {
    if owner.kind != semio_ui_declaration::ui::SurfaceKind::TiledMap {
        return false;
    }
    let (retired_interaction, retired_hover) = SCENE_STATE.with(|cell| {
        let mut states = cell.borrow_mut();
        let Some(state) = states.get_mut(&owner.host_id) else { return (false, false) };
        let interaction = state.map_interaction_owner.as_ref().is_some_and(|current| current.same_component_host(owner));
        let hover = state.map_hover_owner.as_ref().is_some_and(|current| current.same_component_host(owner));
        if interaction {
            state.drag = None;
            state.map_marquee_points.clear();
            state.map_marquee_active = false;
            state.map_interaction_owner = None;
            state.touch_gesture = Default::default();
        }
        if hover {
            state.map_last_hover_json = None;
            state.map_hover_owner = None;
        }
        (interaction, hover)
    });
    if retired_interaction {
        semio_renderer_wgpu_engine_board::tiled_map::retire_map_interaction_owner(owner);
    }
    retired_interaction || retired_hover
}
//#endregion 🧭️TiledMapRetirement
