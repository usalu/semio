//! 🎲️ Puzzle board (2d) rendering surface — WebGPU canvas session wrapping `puzzle_2d_engine`'s
//! headless `BoardHost`/`BoardEngine` compute (constitutional: puzzle-owned rendering surface, moved
//! out of the generic framework `🗺️surface` module — see audit finding "A4" — because it names and
//! `use`s puzzle-specific artifact types directly; keeps the puzzle 2d app's `⚙️engine` slot free of
//! wasm-bindgen/web-sys/wgpu so a workflow runner can drive it headlessly). Mirrors
//! `framework/surface/node-graph`'s `GraphHost`/`GraphSession` split, except the pure host
//! (`BoardHost`) already lives in `infinite_board_port_directed_normal` and is re-exported by this
//! crate's own puzzle-2d engine — this module only owns the wasm session wrapper around it.
//! Browser-only (`wasm32`, non-WASI-P2): mirrors the puzzle-3d/puzzle-5d wasm bridges, gated the
//! same way so this file never links `wasm-bindgen`/`js-sys`/`web-sys` into the `wasm32-wasip2`
//! plugin component.

use crate::editor::puzzle2d::engine::board_host::{puzzle_board_host, puzzle_board_host_normal};
use crate::editor::puzzle2d::engine::{
    canvas, compute_edge_bezier_points, distance_point_to_cubic_bezier, handle_position_on_circle, handle_position_on_rectangle, board_lod_scale_json,
    BoardHost, CubicBez, Point,
};
use crate::Puzzle2dSnapshot;
use semio_os_infinite_board_normal_focus::{wheel_screen, clear_external_link_preview, set_camera_silent, set_preselect_state_silent, set_selection_ids, set_selection_ids_silent};
use semio_os_infinite_board_normal_gestures::{defers_descriptor_sync_from_js, interaction_json, set_drop_preview_json, set_transform_flags, target_regions_json};
use semio_os_infinite_board_normal_scene::{annotation_paint_state_json, handle_positions_json, overlay_paint_state_json};

// #region 🔖️WasmHost
use wasm_bindgen::prelude::*;

use web_sys::HtmlCanvasElement;

use js_sys::Promise;
use semio_framework_async::browser::future_to_promise;
use semio_framework_geometry::ray_from_origin_to_axis_aligned_rectangle_edge;
use std::cell::RefCell;
use std::rc::Rc;
use semio_os_infinite::board_delete_selection;
use semio_os_infinite::board_set_camera;
use semio_os_infinite::board_set_grid_visible;
use semio_os_infinite::board_set_wheel_zoom_active;

#[wasm_bindgen(js_name = boardComputeEdgeBezier)]
pub fn board_compute_edge_bezier(source_px: f64, source_py: f64, source_cx: f64, source_cy: f64, target_px: f64, target_py: f64, target_cx: f64, target_cy: f64) -> Vec<f64> {
    let c = compute_edge_bezier_points(Point::new(source_px, source_py), Point::new(target_px, target_py), Point::new(source_cx, source_cy), Point::new(target_cx, target_cy));
    vec![c.p0.x, c.p0.y, c.p1.x, c.p1.y, c.p2.x, c.p2.y, c.p3.x, c.p3.y]
}

#[wasm_bindgen(js_name = boardDistancePointCubic)]
pub fn board_distance_point_cubic(px: f64, py: f64, p0x: f64, p0y: f64, p1x: f64, p1y: f64, p2x: f64, p2y: f64, p3x: f64, p3y: f64, steps: u32) -> f64 {
    let curve = CubicBez::new(Point::new(p0x, p0y), Point::new(p1x, p1y), Point::new(p2x, p2y), Point::new(p3x, p3y));
    distance_point_to_cubic_bezier(Point::new(px, py), curve, steps.max(1) as usize)
}

#[wasm_bindgen(js_name = boardRayRectEdge)]
pub fn board_ray_rect_edge(hw: f64, hh: f64, ux: f64, uy: f64) -> Vec<f64> {
    let p = ray_from_origin_to_axis_aligned_rectangle_edge(hw, hh, ux, uy);
    vec![p.x, p.y]
}

#[wasm_bindgen(js_name = boardHandlePositionCircle)]
pub fn board_handle_position_circle(cx: f64, cy: f64, radius: f64, angle: f64) -> Vec<f64> {
    let p = handle_position_on_circle(Point::new(cx, cy), radius, angle);
    vec![p.x, p.y]
}

#[wasm_bindgen(js_name = boardHandlePositionRectangle)]
pub fn board_handle_position_rectangle(cx: f64, cy: f64, width: f64, height: f64, angle: f64) -> Vec<f64> {
    let p = handle_position_on_rectangle(Point::new(cx, cy), width, height, angle);
    vec![p.x, p.y]
}

#[wasm_bindgen(js_name = boardRedrawLayoutSnapshotJson)]
pub fn board_redraw_layout_snapshot_json(snapshot_json:&str,options_json:&str,maximum_bytes:u32,maximum_work:u32,progress:js_sys::Function)->Result<String,JsValue>{
 let report=|phase:&str,completed:u64|progress.call2(&JsValue::NULL,&JsValue::from_str(phase),&JsValue::from_f64(completed as f64)).map(|value|value.as_bool().unwrap_or(false)).unwrap_or(false);
 let mut decode_progress=|p:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|report("decode",p.completed as u64);
 let mut encode_progress=|p:semio_framework_value::native_encoding::NativeEncodeProgress|report("encode",p.completed as u64);
 let mut layout_progress=|p:semio_os_infinite::board::schema::layout::LayoutProgress|report("layout",p.completed);
 let mut decode=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum_bytes as usize,&mut decode_progress);
 let mut encode=semio_framework_value::NativeEncodeControl::new(maximum_bytes as usize,&mut encode_progress);
 let mut work=semio_os_infinite::board::schema::layout::LayoutControl::new(maximum_work as u64,&mut layout_progress);
 semio_os_infinite::board::io::text::layout::redraw_snapshot_json(snapshot_json,options_json,&mut decode,&mut work,&mut encode).map_err(|e|JsValue::from_str(&e.to_string()))
}

/// 🔤️ Parses `.puzzle2d` DSL text (`Puzzle2dSnapshot`'s `dsl::DslArtifact` grammar) into the same camelCase JSON shape callers previously got from a hand-authored `*.2d.json` snapshot — lets non-Rust consumers (e.g. Storybook stories) load the real example fixtures without duplicating the DSL grammar.
#[wasm_bindgen(js_name = puzzle2dParseDslJson)]
pub fn puzzle2d_parse_dsl_json(dsl_text: &str) -> Result<String, JsValue> {
    use pack::snapshot::ArtifactDsl;
    let snapshot = Puzzle2dSnapshot::parse_dsl(dsl_text).map_err(|error| JsValue::from_str(&error.to_string()))?;
    Ok(semio_framework_pack_json::to_json_string(&snapshot))
}

// #region 🔖️WasmSession
/// 🖥️ Single WASM entry: one {@link BoardHost}, optional WebGPU surface bound via {@link BoardSession::attach_canvas}.
struct BoardSessionInner {
    host: BoardHost,
    gpu: canvas::gpu_session::CanvasGpuSession,
    gate: canvas::frame_gate::FrameGate,
    scenes: canvas::frame_gate::RevisionCache<canvas::Scene>,
}

impl BoardSessionInner {
    fn set_logical_size_and_maybe_resize_surface(&mut self, lw: u32, lh: u32, dpr: f64, pw: u32, ph: u32) {
        self.host.scene.set_size(lw, lh, dpr);
        self.gpu.resize_surface(pw, ph);
    }

    fn render_frame_gpu(&mut self) -> Result<(), JsValue> {
        let Self { host, gpu, gate, scenes } = self;
        let pending = host.closing.opaque_scene_retirement.get().is_some() || host.closing.opaque_scene_faulted();
        gate.frame(pending, |revision| {
            let scene = scenes.get_or_build(revision, || host.build_vector_scene());
            gpu.render_frame(revision, scene, host.style.canvas_theme.raster_clear)
        }).map(|_| ())
    }
}

#[wasm_bindgen]
pub struct BoardSession {
    state: Rc<RefCell<BoardSessionInner>>,
}

impl BoardSession {
    fn mutate(&self) -> std::cell::RefMut<'_, BoardSessionInner> {
        let mut state = self.state.borrow_mut();
        state.gate.invalidate();
        state
    }
}

#[wasm_bindgen]
impl BoardSession {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self { state: Rc::new(RefCell::new(BoardSessionInner { host: puzzle_board_host(), gpu: canvas::gpu_session::CanvasGpuSession::default(), gate: canvas::frame_gate::FrameGate::default(), scenes: canvas::frame_gate::RevisionCache::default() })) }
    }

    /// 🧠️ Construct a normal-graph session (no handles; edges connect node ids).
    #[wasm_bindgen(js_name = newNormal)]
    pub fn new_normal() -> Self {
        Self { state: Rc::new(RefCell::new(BoardSessionInner { host: puzzle_board_host_normal(), gpu: canvas::gpu_session::CanvasGpuSession::default(), gate: canvas::frame_gate::FrameGate::default(), scenes: canvas::frame_gate::RevisionCache::default() })) }
    }

    #[wasm_bindgen(js_name = gpuReady)]
    pub fn gpu_ready(&self) -> bool {
        self.state.borrow().gpu.gpu_ready()
    }

    #[wasm_bindgen(js_name = isDraggingAreaSelect)]
    pub fn is_dragging_area_select(&self) -> bool {
        self.state.borrow().host.focus.is_dragging_area_select()
    }

    #[wasm_bindgen(js_name = defersDescriptorSyncFromJs)]
    pub fn defers_descriptor_sync_from_js(&self) -> bool {
        match &self.state.borrow().host { __host => defers_descriptor_sync_from_js(&__host.focus, &__host.gestures) }
    }

    /// 🌊️ Binds WebGPU presentation to `canvas` once; `logical_w`/`logical_h` are CSS pixels, `dpr` scales the swapchain backing store; uses `future_to_promise` so wasm-bindgen does not hold `&mut BoardSession` across `await` (avoids `borrow_fail` vs `setSize` during GPU setup).
    #[wasm_bindgen(js_name = attach_canvas)]
    pub fn attach_canvas(&mut self, canvas: HtmlCanvasElement, logical_w: u32, logical_h: u32, dpr: f64) -> Promise {
        let inner = self.state.clone();
        if inner.borrow().gpu.gpu_ready() {
            return future_to_promise(async move { Err(JsValue::from_str("canvas surface already attached")) });
        }
        let lw = logical_w.max(1);
        let lh = logical_h.max(1);
        let dpr = dpr.max(1.0);
        let pw = ((lw as f64 * dpr).round() as u32).max(1);
        let ph = ((lh as f64 * dpr).round() as u32).max(1);
        let canvas = canvas.clone();
        future_to_promise(async move {
            let admission = canvas::gpu_session::CanvasGpuSession::open_canvas(canvas.clone(), pw, ph).await.map_err(|err| JsValue::from_str(&err))?;
            let mut g = inner.borrow_mut();
            g.gate.invalidate();
            if g.gpu.gpu_ready() {
                return Err(JsValue::from_str("canvas surface already attached"));
            }
            g.host.scene.set_size(lw, lh, dpr);
            g.gpu.finish_attach(admission);
            Ok(JsValue::UNDEFINED)
        })
    }

    #[wasm_bindgen(js_name = setSize)]
    pub fn set_size(&mut self, width: u32, height: u32, dpr: f64) {
        let lw = width.max(1);
        let lh = height.max(1);
        let dpr = dpr.max(1.0);
        let pw = ((lw as f64 * dpr).round() as u32).max(1);
        let ph = ((lh as f64 * dpr).round() as u32).max(1);
        let mut inner = self.mutate();
        inner.set_logical_size_and_maybe_resize_surface(lw, lh, dpr, pw, ph);
    }

    #[wasm_bindgen(js_name = setSelectionScreenPreview)]
    pub fn set_selection_screen_preview(&mut self, flat_xy: &[f64]) {
        let mut inner = self.mutate();
        if flat_xy.len() < 4 || flat_xy.len() % 2 != 0 {
            inner.host.focus.set_selection_screen_preview(None);
            return;
        }
        let mut pts = Vec::with_capacity(flat_xy.len() / 2);
        for chunk in flat_xy.chunks_exact(2) {
            pts.push(Point::new(chunk[0], chunk[1]));
        }
        inner.host.focus.set_selection_screen_preview(Some(pts));
    }

    #[wasm_bindgen(js_name = clearSelectionScreenPreview)]
    pub fn clear_selection_screen_preview(&mut self) {
        self.mutate().host.focus.set_selection_screen_preview(None);
    }

    #[wasm_bindgen(js_name = syncDescriptorJson)]
    pub fn sync_descriptor_json(&mut self, json: &str) -> Result<(), JsValue> {
        let mut accepted=|_|true;
        let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(64*1024*1024,&mut accepted);
        let desc=semio_os_infinite::board::io::text::visibility::decode_board_scene_json(json,&mut control).map_err(|error|JsValue::from_str(&error.to_string()))?;
        self.mutate().host.sync_descriptor(&desc).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(())
    }

    #[wasm_bindgen(js_name = setNodePositionsJson)]
    pub fn set_node_positions_json_wasm(&mut self, json: &str) -> Result<(), JsValue> {
        self.mutate().host.scene.set_node_positions_json(json).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = setKindCatalogsJson)]
    pub fn set_board_kind_catalogs_json(&mut self, json: &str) -> Result<(), JsValue> {
        self.mutate().host.style.set_board_kind_catalogs_from_json(json).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = setCanvasThemeJson)]
    pub fn set_canvas_theme_json(&mut self, json: &str) {
        let mut accepted=|_|true;
        let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(64*1024,&mut accepted);
        if let Ok(overlay)=semio_os_infinite::board::io::text::palette::decode_board_palette_overlay_json(json,&mut control){self.mutate().host.style.set_canvas_palette(&overlay);}
    }

    #[wasm_bindgen(js_name = clearIconVectorCache)]
    pub fn clear_icon_vector_cache_wasm(&mut self) {
        self.mutate().host.style.clear_icon_vector_cache();
    }

    #[wasm_bindgen(js_name = loadBoardSnapshotJson)]
    pub fn load_board_snapshot_json(&mut self, json: &str) -> bool {
        let mut accepted=|_|true;
        let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(64*1024*1024,&mut accepted);
        let mut state = self.mutate();
        let host = &mut state.host;
        semio_os_infinite::board::io::text::snapshot_assembly::load_board_snapshot_json(&mut host.scene, &mut host.focus, &mut host.style, &mut host.outbox, json, &mut control)
    }

    #[wasm_bindgen(js_name = setCamera)]
    pub fn set_camera_wasm(&mut self, x: f64, y: f64, zoom: f64) {
        match &mut self.mutate().host { __host => board_set_camera(&mut __host.scene, &mut __host.outbox, x, y, zoom) };
    }

    /// 🎥️ Sets the camera without enqueuing a `camera` event — for re-applying the framing camera after a snapshot re-parse without echoing it back to the program.
    #[wasm_bindgen(js_name = setCameraSilent)]
    pub fn set_camera_silent_wasm(&mut self, x: f64, y: f64, zoom: f64) {
        match &mut self.mutate().host { __host => set_camera_silent(&mut __host.scene, &mut __host.outbox, x, y, zoom) };
    }

    #[wasm_bindgen(js_name = pointerDownScreen)]
    pub fn pointer_down_screen_wasm(&mut self, sx: f64, sy: f64, button: u8, shift: bool, ctrl_or_meta: bool) {
        self.mutate().host.pointer_down_screen(sx, sy, button, shift, ctrl_or_meta);
    }

    #[wasm_bindgen(js_name = pointerMoveScreen)]
    pub fn pointer_move_screen_wasm(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.mutate().host.pointer_move_screen(sx, sy, shift, ctrl_or_meta, alt);
    }

    #[wasm_bindgen(js_name = pickTargetsAtScreenJson)]
    pub fn pick_targets_at_screen_json_wasm(&self, sx: f64, sy: f64) -> String {
        self.state.borrow().host.pick_targets_at_screen_json(sx, sy)
    }

    #[wasm_bindgen(js_name = pointerUpScreen)]
    pub fn pointer_up_screen_wasm(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.mutate().host.pointer_up_screen(sx, sy, shift, ctrl_or_meta, alt);
    }

    #[wasm_bindgen(js_name = pointerCancelScreen)]
    pub fn pointer_cancel_screen_wasm(&mut self) -> bool {
        self.mutate().host.pointer_cancel_screen()
    }

    #[wasm_bindgen(js_name = pointerLeaveScreen)]
    pub fn pointer_leave_screen_wasm(&mut self, alt: bool) {
        self.mutate().host.pointer_leave_screen(alt);
    }

    #[wasm_bindgen(js_name = cancelAreaSelect)]
    pub fn cancel_area_select_wasm(&mut self) -> bool {
        self.mutate().host.cancel_area_select()
    }

    #[wasm_bindgen(js_name = wheelScreen)]
    pub fn wheel_screen_wasm(&mut self, sx: f64, sy: f64, delta_y: f64) {
        match &mut self.mutate().host { __host => wheel_screen(&mut __host.scene, &mut __host.outbox, sx, sy, delta_y) };
    }

    #[wasm_bindgen(js_name = setWheelZoomActive)]
    pub fn set_wheel_zoom_active_wasm(&mut self, active: bool) {
        match &mut self.mutate().host { __host => board_set_wheel_zoom_active(&mut __host.scene, &mut __host.style, active) };
    }

    #[wasm_bindgen(js_name = deleteSelection)]
    pub fn delete_selection_wasm(&mut self) {
        match &mut self.mutate().host { __host => board_delete_selection(&mut __host.scene, &mut __host.outbox, &mut __host.commit) };
    }

    #[wasm_bindgen(js_name = setExtendedSelectionEnabled)]
    pub fn set_extended_selection_enabled_wasm(&mut self, enabled: bool) {
        self.mutate().host.outbox.extended_selection_enabled = enabled;
    }

    #[wasm_bindgen(js_name = drainEventsJson)]
    pub fn drain_events_json_wasm(&mut self) -> String {
        crate::editor::puzzle2d::engine::board_host::drain_board_events_json(&mut self.mutate().host)
    }

    #[wasm_bindgen(js_name = cameraJson)]
    pub fn camera_json(&self) -> String {
        let inner = self.state.borrow();
        semio_framework_pack_json::json!({
            "x": inner.host.scene.camera.x,
            "y": inner.host.scene.camera.y,
            "zoom": inner.host.scene.camera.zoom,
        })
        .to_string()
    }

    #[wasm_bindgen(js_name = overlayPaintStateJson)]
    pub fn overlay_paint_state_json_wasm(&self) -> String {
        match &self.state.borrow().host { __host => overlay_paint_state_json(&__host.scene, &__host.style) }
    }

    #[wasm_bindgen(js_name = annotationPaintStateJson)]
    pub fn annotation_paint_state_json(&self) -> String {
        let state = self.state.borrow();
        annotation_paint_state_json(&state.host.scene, &state.host.style)
    }

    #[wasm_bindgen(js_name = setSelectionOptions)]
    pub fn set_selection_options_wasm(&mut self, method: &str, mode: &str, select_nodes: bool, select_edges: bool, select_handles: bool) {
        self.mutate().host.focus.set_selection_options(method, mode, select_nodes, select_edges, select_handles);
    }

    #[wasm_bindgen(js_name = setHandleLinkCompatJson)]
    pub fn set_handle_link_compat_json(&mut self, json: &str) -> Result<(), JsValue> {
        self.mutate().host.style.set_handle_link_compat_from_json(json).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = setWorldRasterTiling)]
    pub fn set_world_raster_tiling_wasm(&mut self, mode: &str) {
        self.mutate().host.style.set_world_raster_tiling(mode);
    }

    #[wasm_bindgen(js_name = lodScaleJson)]
    pub fn lod_scale_json_wasm(&self) -> String {
        board_lod_scale_json()
    }

    /// 👁️ Shows or hides the world grid (`setGridVisible` on the guest). Never touches snapping.
    #[wasm_bindgen(js_name = setGridVisible)]
    pub fn set_grid_visible_wasm(&mut self, visible: bool) {
        match &mut self.mutate().host { __host => board_set_grid_visible(&mut __host.scene, &mut __host.style, visible) };
    }

    #[wasm_bindgen(js_name = setGridSnapEnabled)]
    pub fn set_grid_snap_enabled_wasm(&mut self, enabled: bool) {
        self.mutate().host.style.set_grid_snap_enabled(enabled);
    }

    #[wasm_bindgen(js_name = setGridFactor)]
    pub fn set_grid_factor_wasm(&mut self, v: f64) -> Result<(), JsValue> {
        self.mutate().host.style.set_grid_factor(v).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = setActiveUtility)]
    pub fn set_active_utility_wasm(&mut self, label: &str) {
        self.mutate().host.set_active_utility(label);
    }

    /// 🕹️ Composes the select utility's gumball handles (`setTransformGumballFlag` on the guest).
    #[wasm_bindgen(js_name = setTransformFlags)]
    pub fn set_transform_flags_wasm(&mut self, move_enabled: bool, rotate_enabled: bool) {
        match &mut self.mutate().host { __host => set_transform_flags(&mut __host.scene, &mut __host.gestures, move_enabled, rotate_enabled) };
    }

    /// 🩺️ The gumball's probe vitals — published as `data-board-transform-json`.
    #[wasm_bindgen(js_name = transformGumballJson)]
    pub fn transform_gumball_json_wasm(&self) -> String {
        self.state.borrow().host.transform_gumball_json()
    }

    /// 🖍️ World extent one area-brush CLICK paints (`setAreaBrushSize` on the guest, in grid cells,
    /// converted to board units by the caller). A click-drag states its own rectangle.
    /// 🏷️ Installs (`Some`) or clears the scene's brush placement prefixes in the board's wire form
    /// (`Board2dScene.placementNaming`); `None` falls back to this session's installed puzzle naming.
    #[wasm_bindgen(js_name = setPlacementNamingJson)]
    pub fn set_placement_naming_json_wasm(&mut self, json: Option<String>) -> Result<(), JsValue> {
        self.mutate().host.style.set_placement_naming_json(json.as_deref()).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = setAreaBrushExtent)]
    pub fn set_area_brush_extent_wasm(&mut self, width: f64, height: f64) {
        self.mutate().host.gestures.set_area_brush_extent(width, height);
    }

    /// 🩺️ Every target region the board holds — published as `data-board-target-regions-json`.
    #[wasm_bindgen(js_name = targetRegionsJson)]
    pub fn target_regions_json_wasm(&self) -> String {
        match &self.state.borrow().host { __host => target_regions_json(&__host.scene, &__host.gestures) }
    }

    /// 🩺️ The live gesture/utility/hover snapshot — published as `data-board-interaction-json`.
    #[wasm_bindgen(js_name = interactionJson)]
    pub fn interaction_json_wasm(&self) -> String {
        match &self.state.borrow().host { __host => interaction_json(&__host.scene, &__host.focus, &__host.gestures) }
    }

    /// 🩺️ Every on-screen handle with its world position, owning node, kind and free/occupied state —
    /// published as `data-board-handle-positions-json`, viewport-bounded and capped by the engine.
    #[wasm_bindgen(js_name = handlePositionsJson)]
    pub fn handle_positions_json_wasm(&self) -> String {
        match &self.state.borrow().host { __host => handle_positions_json(&__host.scene, &__host.style) }
    }

    #[wasm_bindgen(js_name = setSuggestionOffset)]
    pub fn set_suggestion_offset_wasm(&mut self, distance: f64) {
        self.mutate().host.set_suggestion_offset(distance);
    }

    #[wasm_bindgen(js_name = setBrushKindWeights)]
    pub fn set_brush_kind_weights_wasm(&mut self, json: &str) {
        self.mutate().host.set_brush_kind_weights(json);
    }

    #[wasm_bindgen(js_name = setBrushNodeSize)]
    pub fn set_brush_node_size_wasm(&mut self, size: f64) {
        self.mutate().host.set_brush_node_size(size);
    }

    #[wasm_bindgen(js_name = brushCycleCandidate)]
    pub fn brush_cycle_candidate_wasm(&mut self, forward: bool) -> bool {
        self.mutate().host.brush_cycle_candidate(forward)
    }

    #[wasm_bindgen(js_name = brushSetCandidateIndex)]
    pub fn brush_set_candidate_index_wasm(&mut self, index: u32) {
        self.mutate().host.brush_set_candidate_index(index as usize);
    }

    #[wasm_bindgen(js_name = brushOpenSlot)]
    pub fn brush_open_slot_wasm(&mut self, handle_id: &str) {
        self.mutate().host.brush_open_slot(handle_id);
    }

    #[wasm_bindgen(js_name = brushCommitSlot)]
    pub fn brush_commit_slot_wasm(&mut self) {
        self.mutate().host.brush_commit_slot();
    }

    #[wasm_bindgen(js_name = brushCancelSlot)]
    pub fn brush_cancel_slot_wasm(&mut self) {
        self.mutate().host.brush_cancel_slot();
    }

    #[wasm_bindgen(js_name = setBrushSessionJson)]
    pub fn set_brush_session_json_wasm(&mut self, json: &str) -> Result<(), JsValue> {
        self.mutate().host.set_brush_session_mirror_json(json).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = clearBrushSessionJson)]
    pub fn clear_brush_session_json_wasm(&mut self) {
        let _ = self.mutate().host.set_brush_session_mirror_json("");
    }

    #[wasm_bindgen(js_name = setDropPreviewJson)]
    pub fn set_drop_preview_json_wasm(&mut self, json: &str) -> Result<(), JsValue> {
        match &mut self.mutate().host { __host => set_drop_preview_json(&mut __host.scene, &mut __host.brush, json) }.map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = clearDropPreview)]
    pub fn clear_drop_preview_wasm(&mut self) {
        let _ = match &mut self.mutate().host { __host => set_drop_preview_json(&mut __host.scene, &mut __host.brush, "") };
    }

    #[wasm_bindgen(js_name = setLinkSessionJson)]
    pub fn set_link_session_json_wasm(&mut self, json: &str) -> Result<(), JsValue> {
        self.mutate().host.set_external_link_preview_json(json).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen(js_name = clearLinkSessionJson)]
    pub fn clear_link_session_json_wasm(&mut self) {
        match &mut self.mutate().host { __host => clear_external_link_preview(&mut __host.focus, &mut __host.outbox) };
    }

    #[wasm_bindgen(js_name = setOriginalElementStyle)]
    pub fn set_original_element_style_wasm(&mut self, enabled: bool) {
        self.mutate().host.style.set_original_element_style(enabled);
    }

    #[wasm_bindgen(js_name = setAutomaticLod)]
    pub fn set_automatic_lod_wasm(&mut self, enabled: bool) {
        self.mutate().host.style.set_automatic_lod(enabled);
    }

    #[wasm_bindgen(js_name = setForcedDrawLodLabel)]
    pub fn set_forced_draw_lod_label_wasm(&mut self, label: &str) {
        self.mutate().host.style.set_forced_draw_lod_label(label);
    }

    #[wasm_bindgen(js_name = setSelectionIdsJson)]
    pub fn set_selection_ids_json(&mut self, json: &str) -> Result<(), JsValue> {
        let ids: Vec<String> = semio_framework_pack_json::from_json_str(json,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|err| JsValue::from_str(&err.to_string()))?;
        match &mut self.mutate().host { __host => set_selection_ids(&mut __host.scene, &mut __host.focus, &mut __host.outbox, &ids) };
        Ok(())
    }

    #[wasm_bindgen(js_name = setSelectionIdsJsonSilent)]
    pub fn set_selection_ids_json_silent(&mut self, json: &str) -> Result<(), JsValue> {
        let ids: Vec<String> = semio_framework_pack_json::from_json_str(json,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|err| JsValue::from_str(&err.to_string()))?;
        match &mut self.mutate().host { __host => set_selection_ids_silent(&mut __host.scene, &mut __host.focus, &mut __host.outbox, &ids) };
        Ok(())
    }

    #[wasm_bindgen(js_name = setPreselectStateJsonSilent)]
    pub fn set_preselect_state_json_silent(&mut self, json: &str) -> Result<(), JsValue> {
        #[derive(value_derive::FromValue)]
        struct PreselectSync {
            ids: Vec<String>,
            #[value(default, rename = "removedIds")]
            removed_ids: Vec<String>,
        }
        let body: PreselectSync = semio_framework_pack_json::from_json_str(json,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|err| JsValue::from_str(&err.to_string()))?;
        match &mut self.mutate().host { __host => set_preselect_state_silent(&mut __host.scene, &mut __host.focus, &body.ids, &body.removed_ids) };
        Ok(())
    }

    #[wasm_bindgen(js_name = setHoveredIdSilent)]
    pub fn set_hovered_id_silent_wasm(&mut self, id: Option<String>) {
        self.mutate().host.focus.set_hovered_id_silent(id);
    }

    /// 🔗️ Paints the ids a time-travel draft references highlighted (`Board2dScene.highlightedIdsJson`); `[]` clears them.
    #[wasm_bindgen(js_name = setHighlightedIdsJson)]
    pub fn set_highlighted_ids_json_wasm(&mut self, json: &str) -> Result<(), JsValue> {
        let ids: Vec<String> = semio_framework_pack_json::from_json_str(json,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|err| JsValue::from_str(&err.to_string()))?;
        self.mutate().host.focus.set_highlighted_ids(ids);
        Ok(())
    }

    #[wasm_bindgen(js_name = setHoveredKindSilent)]
    pub fn set_hovered_kind_silent_wasm(&mut self, domain: Option<String>, kind_id: Option<String>) {
        self.mutate().host.focus.set_hovered_kind_silent(domain, kind_id);
    }

    #[wasm_bindgen(js_name = encodedSceneHint)]
    pub fn encoded_scene_hint_wasm(&self) -> usize {
        self.state.borrow().host.encoded_scene_hint()
    }

    /// 🎨️ Presents one frame when a GPU surface is attached; otherwise no-operation `Ok`.
    #[wasm_bindgen(js_name = renderFrame)]
    pub fn render_frame(&mut self) -> Result<(), JsValue> {
        self.state.borrow_mut().render_frame_gpu()
    }
}
// #endregion 🔖️WasmSession
// #endregion 🔖️WasmHost
