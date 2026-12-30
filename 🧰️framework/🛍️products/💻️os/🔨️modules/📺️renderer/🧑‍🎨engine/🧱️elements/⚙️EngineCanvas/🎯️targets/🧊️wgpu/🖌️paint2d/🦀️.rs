//! 🖌️ Paint2d layers, context menu targets, marquee and pointer.
//!
//! Paint2d layer pick, the context menu targets, the marquee and the pointer button, move and wheel handlers.

use super::board2d::with_board_host;
use semio_renderer_wgpu_engine_registry::engine_surface_registry::engine_camera_from_json;
use semio_renderer_wgpu_engine_registry::engine_surface_registry::{NodeGraphEngine, ENGINE_SURFACES};
use crate::element_contracts::WorkerCell;
use semio_framework_canvas as canvas;
pub use semio_framework_surface::paint::PixelKeyInput;
use semio_framework_surface::paint::RasterHost;
use serde_json::{json, Value};
use std::collections::HashMap;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_declaration::ui::UiComponentSceneNode;

#[path = "🎛️chips/🦀️.rs"]
pub mod chips;

//#region Paint2d
/** 🕹️ Raster's framework-owned layer interaction domain and its one granularity — the same pair
 * `✏️editor/🦀️.rs`'s `.interaction(InteractionDefinition { id: "layers", granularities: [layer] })`
 * declares, and the same pair React dispatches `interactionHover`/`interactionSelect` under. Raster
 * declares NO bespoke `setHover`: the bespoke verbs were refused "undeclared-action" on every
 * pointer move (ticket 26/09/05/RASTER-PLUGIN-END-TO-END).
 *
 * @see `🧱️elements/🖌️Paint2dHost/🟦️.tsx` — `PAINT2D_INTERACTION_DOMAIN` */
const PAINT2D_INTERACTION_DOMAIN: &str = "layers";
const PAINT2D_LAYER_GRANULARITY: &str = "layer";

pub fn with_raster_host_mut<R>(surface_id: &str, f: impl FnOnce(&mut RasterHost) -> R) -> Option<R> {
    ENGINE_SURFACES.with(|cell| {
        let mut map = cell.borrow_mut();
        let entry = map.get_mut(surface_id)?;
        let host = entry.raster_host.as_mut()?;
        let result = f(host);
        entry.scene_revision = entry.scene_revision.wrapping_add(1);
        Some(result)
    })
}

/// 📐️ Publishes a changed Composite extent through the bounded surface action queue.
pub fn report_paint2d_composite_viewport(scene: &UiComponentSceneNode, window_id: &str, bounds: Rect, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(paint) = scene.paint_2d.as_ref() else { return Ok(false) };
    ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.borrow_mut();
        let Some(entry) = registry.get_mut(&scene.host_id) else { return Ok(false) };
        if paint.view_mode != "composite" && paint.view_mode != "viewer" {
            entry.raster_sync_cache.composite_viewport_report = None;
            return Ok(false);
        }
        if !bounds.w.is_finite() || !bounds.h.is_finite() || bounds.w.round() < 1.0 || bounds.h.round() < 1.0 { return Ok(false); }
        let width = bounds.w.round() as u32;
        let height = bounds.h.round() as u32;
        let window = semio_renderer_wgpu_engine_registry::engine_surface_registry::EngineSurfaceId::try_from_str(window_id).map_err(|_| semio_ui_action::BoundedActionFault::Structure)?;
        let controller = semio_renderer_wgpu_engine_registry::engine_surface_registry::EngineSurfaceId::try_from_str(&scene.controller_id).map_err(|_| semio_ui_action::BoundedActionFault::Structure)?;
        let report = (window, controller, width, height);
        if entry.raster_sync_cache.composite_viewport_report == Some(report) { return Ok(false); }
        let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setCompositeViewport", "windowId", window_id, "width", "height"])?;
        let mut batch = input.reserve_actions(1, bytes)?;
        batch.action(&scene.controller_id, "setCompositeViewport", bytes, |builder| {
            builder.begin_object(None)?;
            builder.string(Some("windowId"), window_id)?;
            builder.number(Some("width"), f64::from(width))?;
            builder.number(Some("height"), f64::from(height))?;
            builder.end_container()
        })?;
        batch.publish()?;
        entry.raster_sync_cache.composite_viewport_report = Some(report);
        Ok(true)
    })
}

/// 🖱️ The topmost pixel layer under a surface-local point — the wgpu twin of
/// `resolveTargetsAtClient`'s `pickTargetsAtScreenJson(...)` read, narrowed to the `layer`
/// granularity that raster's interaction domain actually declares.
pub fn paint2d_pick_layer(surface_id: &str, sx: f64, sy: f64) -> Option<String> {
    ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let host = map.get(surface_id)?.raster_host.as_ref()?;
        let hits: Vec<Value> = serde_json::from_str(&host.pick_targets_at_screen_json(sx, sy)).ok()?;
        hits.iter().find(|hit| hit.get("domain").and_then(Value::as_str) == Some("pixel")).and_then(|hit| hit.get("id").and_then(Value::as_str)).map(str::to_owned)
    })
}

//#region 🖱️ContextMenuTargets
/// 🖱️ Every pick target under a surface-local point, as the `hits` rows a context-menu request
/// carries — the wgpu twin of each React host's `JSON.parse(session.pickTargetsAtScreenJson(sx, sy))
/// .map(target => ({ domain, id, label }))`. Order is the host's own most-general-last order, which
/// is what React sends and what a plugin's `hits[0]` reads as "the thing under the pointer".
pub fn pick_target_hits(json: &str) -> Vec<semio_ui_declaration::ui::ContextMenuHit> {
    serde_json::from_str::<Vec<Value>>(json)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|target| {
            let domain = target.get("domain").and_then(Value::as_str)?.to_string();
            let id = target.get("id").and_then(Value::as_str)?.to_string();
            Some(semio_ui_declaration::ui::ContextMenuHit { domain, id, label: target.get("label").and_then(Value::as_str).map(str::to_owned) })
        })
        .collect()
}

/// 🖱️ `nodes`/`edges`/`handles` off a node-graph host's own selection read, tolerating both the
/// object form and the bare id array — port of `parseSelectionDomainsFromSession`
/// (`🧱️elements/🌐️World3dHost/🟦️.tsx:1801`).
pub fn selection_domains(json: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let Ok(parsed) = serde_json::from_str::<Value>(json) else {
        return (Vec::new(), Vec::new(), Vec::new());
    };
    if let Some(array) = parsed.as_array() {
        return (array.iter().filter_map(Value::as_str).map(str::to_owned).collect(), Vec::new(), Vec::new());
    }
    let list = |primary: &str, fallback: &str| -> Vec<String> { parsed.get(primary).or_else(|| parsed.get(fallback)).and_then(Value::as_array).map(|ids| ids.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default() };
    (list("nodes", "nodes"), list("edges", "edgeIds"), list("handles", "handleIds"))
}

/// 🕸️ One node-graph right-click's surface target: the pick targets under the point plus the live
/// selection split into React's `node`/`edge`/`handle` groups — port of `NodeGraph`'s own
/// `onContextMenu` (`🧱️elements/🕸️NodeGraph/🟦️.tsx:3509`, `selectionGroupsFromDomains`).
pub fn node_graph_context_menu_target(surface_id: &str, sx: f64, sy: f64) -> (Vec<semio_ui_declaration::ui::ContextMenuHit>, Vec<semio_ui_declaration::ui::ContextMenuSelectionGroup>) {
    ENGINE_SURFACES
        .with(|cell| {
            let map = cell.borrow();
            let engine = map.get(surface_id)?.node_graph.as_ref()?;
            let (picks, domains) = match engine {
                NodeGraphEngine::Flow(host) => (host.pick_targets_at_screen_json(sx, sy), host.selection_domains()),
                NodeGraphEngine::Dag(host) => (host.pick_targets_at_screen_json(sx, sy), host.dag.graph.selection_domains()),
            };
            let (nodes,edges,handles)=(domains.nodes,domains.edges,domains.handles);
            let mut selection = Vec::new();
            for (domain, ids) in [("node", nodes), ("edge", edges), ("handle", handles)] {
                if !ids.is_empty() {
                    selection.push(semio_ui_declaration::ui::ContextMenuSelectionGroup { domain: domain.into(), ids });
                }
            }
            Some((pick_target_hits(&picks), selection))
        })
        .unwrap_or_default()
}

/// 🖥️ One board-2d right-click's surface target: every canvas pick target under the point, plus the
/// scene's own selection as the `node` group — port of `Board2dHost`'s `onContextMenu`
/// (`🧱️elements/🖥️Board2dHost/🟦️.tsx:1355`).
pub fn board2d_context_menu_target(surface_id: &str, selection_json: &str, sx: f64, sy: f64) -> (Vec<semio_ui_declaration::ui::ContextMenuHit>, Vec<semio_ui_declaration::ui::ContextMenuSelectionGroup>) {
    let hits = with_board_host(surface_id, |host| pick_target_hits(&host.pick_targets_at_screen_json(sx, sy))).unwrap_or_default();
    let ids: Vec<String> = serde_json::from_str(selection_json).unwrap_or_default();
    let selection = if ids.is_empty() { Vec::new() } else { vec![semio_ui_declaration::ui::ContextMenuSelectionGroup { domain: "node".into(), ids }] };
    (hits, selection)
}

/// 🖌️ One paint-2d right-click's surface target: the raster host's pick targets, fresh at the click
/// point (raster keeps no cached hover), plus the scene's selection as the `layer` group — port of
/// `Paint2dHost`'s `onContextMenu` (`🧱️elements/🖌️Paint2dHost/🟦️.tsx:540`).
pub fn paint2d_context_menu_target(surface_id: &str, selection_json: &str, sx: f64, sy: f64) -> (Vec<semio_ui_declaration::ui::ContextMenuHit>, Vec<semio_ui_declaration::ui::ContextMenuSelectionGroup>) {
    let hits = ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        map.get(surface_id).and_then(|entry| entry.raster_host.as_ref()).map(|host| pick_target_hits(&host.pick_targets_at_screen_json(sx, sy))).unwrap_or_default()
    });
    let ids: Vec<String> = serde_json::from_str(selection_json).unwrap_or_default();
    let selection = if ids.is_empty() { Vec::new() } else { vec![semio_ui_declaration::ui::ContextMenuSelectionGroup { domain: "layer".into(), ids }] };
    (hits, selection)
}

/// ✏️ One text-editor right-click's surface target: the editor's own pick targets under the point and
/// the `text` context a menu resolver reads (caret, whether a selection exists, whether rename and
/// completions are offered) — port of `TextEditor`'s `onContextMenu`
/// (`🧱️elements/✏️TextEditor/🟦️.tsx:479`). `selection` stays empty: the editor reports its text state
/// through `text`, never as selection groups.
pub fn text_editor_context_menu_target(scene: &UiComponentSceneNode, inner: Rect, x: f32, y: f32) -> (Vec<semio_ui_declaration::ui::ContextMenuHit>, Option<semio_ui_declaration::ui::ContextMenuTextContext>) {
    let sx = f64::from(x - inner.x);
    let sy = f64::from(y - inner.y);
    ENGINE_SURFACES
        .with(|cell| {
            let map = cell.borrow();
            let host = map.get(&scene.host_id)?.editor.as_ref()?;
            let editor = scene.text_editor.as_ref();
            let text = semio_ui_declaration::ui::ContextMenuTextContext {
                caret: host.caret(),
                has_selection: host.anchor() != host.caret(),
                word: None,
                can_rename: editor.and_then(|editor| editor.rename_json.as_deref()).is_some(),
                has_completions: editor.and_then(|editor| editor.completions_json.as_deref()).is_some_and(|json| json != "[]"),
            };
            Some((pick_target_hits(&host.pick_targets_at_screen_json(sx, sy)), Some(text)))
        })
        .unwrap_or_default()
}
//#endregion 🖱️ContextMenuTargets

/// 🎯️ `[{ granularity, id }]` — the `targets` string both interaction verbs carry, byte-identical to
/// React's `JSON.stringify(targets)` in `world3dHoverActionArgs`/`world3dSelectionActionArgs`.
fn interaction_targets_json(granularity: &str, ids: &[String]) -> String {
    serde_json::to_string(&ids.iter().map(|id| json!({ "granularity": granularity, "id": id })).collect::<Vec<_>>()).unwrap_or_else(|_| "[]".into())
}

pub(super) fn write_interaction_hover(batch: &mut semio_ui_action::BoundedActionBatchReservation<'_>, controller_id: &str, domain_id: &str, targets: &str) -> Result<(), semio_ui_action::BoundedActionFault> {
    let bytes = semio_ui_action::checked_action_string_bytes(&[controller_id, "interactionHover", "domainId", domain_id, "channel", "pointer", "targets", targets])?;
    batch.action(controller_id, "interactionHover", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("domainId"), domain_id)?;
        builder.string(Some("channel"), "pointer")?;
        builder.string(Some("targets"), targets)?;
        builder.end_container()
    })
}

fn write_interaction_select(batch: &mut semio_ui_action::BoundedActionBatchReservation<'_>, controller_id: &str, domain_id: &str, targets: &str, merge: &str) -> Result<(), semio_ui_action::BoundedActionFault> {
    let bytes = semio_ui_action::checked_action_string_bytes(&[controller_id, "interactionSelect", "domainId", domain_id, "targets", targets, "merge", merge, "method", "pick"])?;
    batch.action(controller_id, "interactionSelect", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("domainId"), domain_id)?;
        builder.string(Some("targets"), targets)?;
        builder.string(Some("merge"), merge)?;
        builder.string(Some("method"), "pick")?;
        builder.end_container()
    })
}

fn write_surface_camera(batch: &mut semio_ui_action::BoundedActionBatchReservation<'_>, scene: &UiComponentSceneNode, window_id: Option<&str>, camera: (f64, f64, f64)) -> Result<(), semio_ui_action::BoundedActionFault> {
    let controller_id = scene.controller_id.as_str();
    let mut fields = vec![controller_id, "setCamera", "surfaceId", scene.surface_id.as_str(), "camera", "x", "y", "zoom"];
    if let Some(window_id) = window_id { fields.extend(["windowId", window_id]); }
    let bytes = semio_ui_action::checked_action_string_bytes(&fields)?;
    batch.action(controller_id, "setCamera", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), &scene.surface_id)?;
        if let Some(window_id) = window_id { builder.string(Some("windowId"), window_id)?; }
        builder.begin_object(Some("camera"))?;
        builder.number(Some("x"), camera.0)?;
        builder.number(Some("y"), camera.1)?;
        builder.number(Some("zoom"), camera.2)?;
        builder.end_container()?;
        builder.end_container()
    })
}

/// 🖌️ Whether this utility puts the surface in selection mode rather than paint mode — React's
/// `isPaint2dSelectionUtility`.
fn paint2d_selection_utility(active_utility: &str) -> bool {
    matches!(active_utility, "selectLayers" | "selectMarquee" | "selectEllipse" | "selectLasso" | "selectWand")
}

/// 🕹️ The merge mode a modifier combination selects — the wgpu twin of `marqueeModeFromModifiers`.
fn paint2d_merge_mode(shift: bool, ctrl_or_meta: bool) -> &'static str {
    if shift && ctrl_or_meta {
        "intersect"
    } else if shift {
        "add"
    } else if ctrl_or_meta {
        "subtract"
    } else {
        "replace"
    }
}

/// 🎨️ Explicit selection modifiers override the window's pixel merge setting.
fn paint2d_pixel_merge_mode(shift: bool, subtract: bool, fallback: Option<&str>) -> &str {
    if shift || subtract { paint2d_merge_mode(shift, subtract) } else {
        match fallback { Some("add") => "add", Some("subtract") => "subtract", Some("intersect") => "intersect", _ => "replace" }
    }
}

/// 🕹️ `selectionMergeIds` — the id list `interactionSelect` carries once a merge mode is applied to
/// the scene's current selection.
fn paint2d_merge_ids(mode: &str, current: &[String], next: &[String]) -> Vec<String> {
    match mode {
        "add" => {
            let mut merged = current.to_vec();
            for id in next {
                if !merged.contains(id) {
                    merged.push(id.clone());
                }
            }
            merged
        }
        "subtract" => current.iter().filter(|id| !next.contains(id)).cloned().collect(),
        _ => next.to_vec(),
    }
}

//#region Paint2dMarquee
/// 📏️ `PAINT_2D_MARQUEE_THRESHOLD_PX` (`🖌️Paint2dHost/🟦️.tsx:45`) — how far the pointer must travel
/// before a selection press becomes a marquee rather than a single-point pick.
const PAINT2D_MARQUEE_THRESHOLD_PX: f32 = 4.0;

/// 🖱️ One live paint-2d marquee gesture, the wgpu twin of `marqueeRef` in `🖌️Paint2dHost/🟦️.tsx:168`.
/// `points` holds the lasso path, or the two rectangle corners.
#[derive(Clone, Debug, Default)]
struct Paint2dMarquee {
    tracking: bool,
    pub(super) active: bool,
    pub(super) start: (f32, f32),
    points: Vec<(f32, f32)>,
    /// 🧭️ The navigator's own middle-button pan anchor (`panRef`, `🖌️Paint2dHost/🟦️.tsx:430`). A
    /// navigator surface runs no marquee, so the two gestures share one per-surface slot.
    pan_last: Option<(f32, f32)>,
    recenter_target: Option<String>,
}

/// 🧮️ Marquee gestures are per SURFACE and never outlive one press/release pair, so a plain map
/// keyed by surface id is the whole bound — the same shape `scenes`' own `map_marquee_points` uses.
static PAINT2D_MARQUEES: WorkerCell<HashMap<String, Paint2dMarquee>> = WorkerCell::new(Default::default);
struct Paint2dPixelCandidate {utility:String,intent:semio_framework_surface::paint::RasterSelectionIntent,method:String,mode:String,path:String,cursor:usize,submitted:Option<semio_ui_wgpu_input::RetainedInputActionHandle>,progress:(u64,u64)}
static PAINT2D_PIXEL_CANDIDATES: WorkerCell<HashMap<String, Paint2dPixelCandidate>> = WorkerCell::new(Default::default);

pub fn paint2d_pixel_selection_work_pending()->bool{PAINT2D_PIXEL_CANDIDATES.with(|cell|{let mut candidates=cell.borrow_mut();candidates.retain(|id,entry|{let valid=ENGINE_SURFACES.with(|surfaces|surfaces.borrow().get(id).and_then(|surface|surface.raster_host.as_ref()).is_some_and(|host|entry.intent.matches(host)));if !valid{if let Some(handle)=&entry.submitted{handle.cancel();}}valid});!candidates.is_empty()})}
pub fn paint2d_pixel_selection_progress(surface_id:&str)->Option<(u64,u64)>{PAINT2D_PIXEL_CANDIDATES.with(|cell|cell.borrow().get(surface_id).map(|entry|entry.progress))}

/// ⎋️ Cancels only active selection work, preserving the last published coverage.
pub fn cancel_paint2d_pixel_selection(surface_id:&str)->bool{
    let cancelled=PAINT2D_PIXEL_CANDIDATES.with(|cell|{if let Some(entry)=cell.borrow_mut().remove(surface_id){if let Some(handle)=entry.submitted{handle.cancel();}true}else{false}});
    let tracking=with_paint2d_marquee(surface_id,|marquee|{let tracking=marquee.tracking;if tracking{*marquee=Paint2dMarquee::default();}tracking});
    let anchored=with_raster_host_mut(surface_id,|host|host.cancel_keyboard_marquee()).unwrap_or(false);
    cancelled||tracking||anchored
}

/// ⏳️ Encodes a bounded path grant; the config owner computes and publishes selection coverage.
pub fn advance_paint2d_pixel_selection_into(scene:&UiComponentSceneNode,window_id:&str,input:&mut semio_ui_wgpu_input::InputState<ActionDescriptor>)->Result<(u64,u64,bool),semio_ui_action::BoundedActionFault>{
    PAINT2D_PIXEL_CANDIDATES.with(|cell|{
        let mut candidates=cell.borrow_mut();
        let Some(entry)=candidates.get_mut(&scene.host_id)else{return Ok((0,0,true));};
        let valid=scene.paint_2d.as_ref().is_some_and(|paint|paint.active_utility==entry.utility)&&with_raster_host_mut(&scene.host_id,|host|entry.intent.matches(host)).unwrap_or(false);
        if !valid{if let Some(handle)=&entry.submitted{handle.cancel();}candidates.remove(&scene.host_id);return Ok((0,0,true));}
        if let Some(handle)=&entry.submitted{
            if let Some((copied,total))=input.retained_action_progress(handle){entry.progress=(copied as u64,total as u64);return Ok((copied as u64,total as u64,false));}
            candidates.remove(&scene.host_id);return Ok((0,0,true));
        }
        if entry.path.is_empty(){entry.path.push('[');}
        let end=entry.intent.points.len().min(entry.cursor+64);
        for point in &entry.intent.points[entry.cursor..end]{if entry.cursor>0{entry.path.push(',');}entry.path.push_str(&format!("[{:e},{:e}]",point[0],point[1]));entry.cursor+=1;}
        entry.progress=(entry.cursor as u64,entry.intent.points.len() as u64);
        if end<entry.intent.points.len(){return Ok((entry.progress.0,entry.progress.1,false));}
        if input.retained_action_pending(){return Ok((entry.progress.0,entry.progress.1,false));}
        entry.path.push(']');
        use semio_framework_value::{DslValue,Number};
        let intent=&entry.intent;
        let args=DslValue::Object(vec![("layerId".into(),DslValue::String(intent.layer_id.clone())),("target".into(),DslValue::String(intent.target.into())),("expectedImageKey".into(),intent.image_key.clone().map_or(DslValue::Null,DslValue::String)),("width".into(),DslValue::Number(Number::UInt(u64::from(intent.width)))),("height".into(),DslValue::Number(Number::UInt(u64::from(intent.height)))),("method".into(),DslValue::String(entry.method.clone())),("mode".into(),DslValue::String(entry.mode.clone()))]);
        let mut args=args;let DslValue::Object(fields)=&mut args else{return Err(semio_ui_action::BoundedActionFault::Structure);};fields.push(("windowId".into(),DslValue::String(window_id.into())));
        input.begin_retained_string_action_owned(ActionDescriptor {controller_id:scene.controller_id.clone(),action:"selectPixels".into(),args:Some(args)},"path".into(),std::mem::take(&mut entry.path))?;
        entry.submitted=input.retained_action_handle();Ok((entry.progress.0,entry.progress.1,false))
    })
}

fn with_paint2d_marquee<R>(surface_id: &str, f: impl FnOnce(&mut Paint2dMarquee) -> R) -> R {
    PAINT2D_MARQUEES.with(|cell| {
        let mut map = cell.borrow_mut();
        f(map.entry(surface_id.to_string()).or_default())
    })
}

fn paint2d_marquee_snapshot(surface_id: &str) -> Option<Paint2dMarquee> {
    PAINT2D_MARQUEES.with(|cell| cell.borrow().get(surface_id).filter(|marquee| marquee.active).cloned())
}

/// 🖱️ The selection METHOD a utility puts the surface in — `paint2dSelectionMethod`
/// (`🖌️Paint2dHost/🟦️.tsx:101`). `selectWand` is a selection utility with no marquee gesture.
fn paint2d_selection_method(active_utility: &str) -> Option<&'static str> {
    match active_utility {
        "selectLayers" | "selectMarquee" => Some("rectangle"),
        "selectEllipse" => Some("ellipse"),
        "selectLasso" => Some("lasso"),
        _ => None,
    }
}

/// 🖱️ The marquee path as `marquee_hits_json` wants it, plus the crossing flag React derives from
/// `marqueeCoverageFromGesture` (a right-to-left drag is a partial/crossing marquee).
fn paint2d_marquee_path(marquee: &Paint2dMarquee, lasso: bool, point: (f32, f32)) -> (Vec<[f32; 2]>, bool) {
    let points: Vec<[f32; 2]> = if lasso { marquee.points.iter().chain(std::iter::once(&point)).map(|(x, y)| [*x, *y]).collect() } else { vec![[marquee.start.0, marquee.start.1], [point.0, point.1]] };
    let crossing = ui_scene::math::marquee_is_crossing_from_path(&points, lasso);
    (points, crossing)
}

/// 🖌️ The overlay a live marquee paints, in SURFACE-LOCAL coordinates, or `None` when no marquee is
/// running — read by the scene paint's overlay phase. React renders the same gesture as a
/// `SelectionMarquee` element layered over the canvas (`🖌️Paint2dHost/🟦️.tsx:178`).
pub fn paint2d_marquee_overlay(surface_id: &str, active_utility: &str) -> Option<(Vec<[f32; 2]>, bool, bool)> {
    let lasso = paint2d_selection_method(active_utility)? == "lasso";
    let marquee = paint2d_marquee_snapshot(surface_id)?;
    let last = marquee.points.last().copied().unwrap_or(marquee.start);
    let (points, crossing) = paint2d_marquee_path(&marquee, lasso, last);
    (points.len() >= 2).then_some((points, crossing, lasso))
}

/// 🧭️ The navigator's "you are here" rectangle in navigator-surface-local coordinates — the wgpu twin
/// of `session.navigatorViewportOverlayJson(scene.compositeCameraJson, scene.compositeViewportJson)` and the
/// `overlayRect` React draws from it (`🖌️Paint2dHost/🟦️.tsx:275`). `None` whenever the scene is not a
/// navigator, carries no composite viewport, or the host refuses the query.
pub fn paint2d_navigator_overlay_rect(scene: &UiComponentSceneNode) -> Option<[f32; 4]> {
    let paint = scene.paint_2d.as_ref()?;
    if paint.view_mode != "navigator" {
        return None;
    }
    let viewport_json = paint.composite_viewport_json.as_deref()?;
    let camera_json = paint.composite_camera_json.as_deref()?;
    let json = ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        map.get(&scene.host_id)?.raster_host.as_ref()?.navigator_viewport_overlay_json(camera_json, viewport_json).ok()
    })?;
    let value: Value = serde_json::from_str(&json).ok()?;
    let read = |key: &str| value.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let rect = [read("x"), read("y"), read("width"), read("height")];
    (rect[2] > 0.0 && rect[3] > 0.0).then_some(rect)
}
//#endregion Paint2dMarquee

fn paint2d_recenter_composite(scene: &UiComponentSceneNode, origin_window_id: &str, target_window_id: &str, inner: Rect, x: f32, y: f32, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some((cx, cy, zoom)) = with_raster_host_mut(&scene.host_id, |host| engine_camera_from_json(&host.camera_json())).flatten() else { return Ok(false); };
    let viewport = canvas::camera::Viewport { width: inner.w.max(1.0) as u32, height: inner.h.max(1.0) as u32, dpr: 1.0 };
    let camera = canvas::camera::Camera { x: cx, y: cy, zoom };
    let point = canvas::camera::screen_to_world(&camera, &viewport, canvas::Point::new(f64::from(x - inner.x), f64::from(y - inner.y)));
    publish_recenter_composite(scene, origin_window_id, target_window_id, point.x, point.y, input)
}

fn publish_sample_color(scene: &UiComponentSceneNode, window_id: &str, color: [u8; 4], input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let value = format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2]);
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setBrushColor", "windowId", window_id, "value", &value])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, "setBrushColor", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("windowId"), window_id)?;
        builder.string(Some("value"), &value)?;
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(true)
}

/// 🖌️ `[` and `]` on a focused canvas step the brush by one pixel, as React's canvas does.
fn publish_brush_size(scene: &UiComponentSceneNode, window_id: &str, size: f64, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setBrushSize", "windowId", window_id, "value"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, "setBrushSize", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("windowId"), window_id)?;
        builder.number(Some("value"), size)?;
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(true)
}

fn publish_mask_value(scene: &UiComponentSceneNode, window_id: &str, value: u8, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setMaskValue", "windowId", window_id, "value"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, "setMaskValue", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("windowId"), window_id)?;
        builder.number(Some("value"), f64::from(value))?;
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(true)
}

fn publish_recenter_composite(scene: &UiComponentSceneNode, origin_window_id: &str, target_window_id: &str, x: f64, y: f64, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "recenterComposite", "targetWindowId", target_window_id, "windowId", origin_window_id, "x", "y"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, "recenterComposite", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("targetWindowId"), target_window_id)?;
        builder.string(Some("windowId"), origin_window_id)?;
        builder.number(Some("x"), x)?;
        builder.number(Some("y"), y)?;
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(true)
}

fn paint2d_selection(scene: &UiComponentSceneNode) -> Vec<String> {
    scene.paint_2d.as_ref().and_then(|paint| serde_json::from_str::<Vec<String>>(&paint.selection_json).ok()).unwrap_or_default()
}

/** 🖱️ One paint-2d pointer press or release. Selection utilities pick a layer and publish
 * `interactionSelect`; every other utility is a brush gesture driven straight into the `RasterHost`,
 * whose resulting camera is republished as `setCamera` exactly as React's `onPointerUp` does.
 *
 * @see `🧱️elements/🖌️Paint2dHost/🟦️.tsx` — `onPointerDown`/`onPointerUp` */
/// 🧭️ Navigator panning moves its own camera; primary selection recenters the linked Composite.
///
/// 🖱️ React arms `marqueeRef` on the press and only promotes it to a real marquee once the
/// pointer travels (`🖌️Paint2dHost/🟦️.tsx:438`), so a press that never moves stays a pick.
///
/// 🖱️ A committed MARQUEE takes the release: it asks the host which pixel layers the path
/// covers and publishes them merged, never the single point under the pointer
/// (`commitMarqueeSelection`, `🖌️Paint2dHost/🟦️.tsx:406-420`).
///
/// 🖱️ React reaches `onSelectTarget(target, …)` only through a resolved pick, so an empty
/// release is a dismissed pick menu, never a selection clear.
pub fn paint2d_pointer_button_into(
    scene: &UiComponentSceneNode,
    window_id: &str,
    inner: Rect,
    x: f32,
    y: f32,
    down: bool,
    button: i16,
    shift: bool,
    ctrl_or_meta: bool,
    input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>,
) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(paint) = scene.paint_2d.as_ref() else {
        return Ok(false);
    };
    if paint.view_mode == "navigator" || paint.view_mode == "viewer" {
        let pan = if down {
            button == 1 || (button == 0 && (paint.active_utility == "panCanvas" || semio_renderer_wgpu_contracts::canvas_space_held()))
        } else {
            matches!(button, 0 | 1) && with_paint2d_marquee(&scene.host_id, |gesture| gesture.pan_last.is_some())
        };
        if pan {
            with_paint2d_marquee(&scene.host_id, |gesture| {
                gesture.recenter_target = None;
                gesture.pan_last = down.then_some((x, y));
            });
            let sx = f64::from(x - inner.x);
            let sy = f64::from(y - inner.y);
            if down {
                let _ = with_raster_host_mut(&scene.host_id, |host| host.pointer_down_screen(sx, sy, 1));
                return Ok(true);
            }
            let Some(camera) = with_raster_host_mut(&scene.host_id, |host| {
                host.pointer_move_screen(sx, sy);
                host.pointer_up_screen(sx, sy);
                engine_camera_from_json(&host.camera_json())
            }).flatten() else { return Ok(false); };
            let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setCamera", "surfaceId", &scene.surface_id, "windowId", window_id, "camera", "x", "y", "zoom"])?;
            let mut batch = input.reserve_actions(1, bytes)?;
            write_surface_camera(&mut batch, scene, Some(window_id), camera)?;
            batch.publish()?;
            return Ok(true);
        }
        if button == 0 && paint.view_mode == "navigator" {
            if down {
                let target = paint.composite_window_id.clone();
                let armed = target.is_some();
                with_paint2d_marquee(&scene.host_id, |gesture| gesture.recenter_target = target);
                return Ok(armed);
            }
            if let Some(target) = with_paint2d_marquee(&scene.host_id, |gesture| gesture.recenter_target.take()) {
                return paint2d_recenter_composite(scene, window_id, &target, inner, x, y, input);
            }
        }
        return Ok(false);
    }
    if button == 0 {
        if let Some(handled) = chips::chip_pointer(scene, x, y, down, input)? {
            return Ok(handled);
        }
    }
    let sx = f64::from(x - inner.x);
    let sy = f64::from(y - inner.y);
    let space_pan = button == 0 && if down { semio_renderer_wgpu_contracts::canvas_space_held() } else { with_paint2d_marquee(&scene.host_id, |marquee| marquee.pan_last.is_some()) };
    let button = if space_pan { 1 } else { button };
    if button == 0 && down && with_raster_host_mut(&scene.host_id, |host| host.guide_pointer_down(sx, sy)).unwrap_or(false) {
        return Ok(true);
    }
    if button == 0 && !down && with_raster_host_mut(&scene.host_id, |host| host.guide_pointer_up(sx, sy)).unwrap_or(false) {
        flush_paint2d_guide(scene, input)?;
        return Ok(true);
    }
    if button == 0 && down && paint.active_utility == "sampleColor" {
        if paint.paint_target == "mask" {
            let Some(value)=with_raster_host_mut(&scene.host_id,|host|host.sample_mask_screen(sx,sy)).flatten() else{return Ok(false);};
            return publish_mask_value(scene, window_id, value, input);
        }
        let Some(color)=with_raster_host_mut(&scene.host_id,|host|host.sample_color_screen(sx,sy)).flatten() else{return Ok(false);};
        return publish_sample_color(scene, window_id, color, input);
    }
    if button == 0 && !down && paint.active_utility == "sampleColor" {return Ok(false);}
    if button == 1 {
        with_paint2d_marquee(&scene.host_id, |marquee| marquee.pan_last = down.then_some((x, y)));
    }
    if button != 0 && button != 1 { return Ok(false); }
    if button == 0 && paint2d_selection_utility(&paint.active_utility) {
        let method = paint2d_selection_method(&paint.active_utility);
        if down {
            cancel_paint2d_pixel_selection(&scene.host_id);
            if method.is_some() {
                with_paint2d_marquee(&scene.host_id, |marquee| {
                    *marquee = Paint2dMarquee { tracking: true, active: false, start: (x, y), points: vec![(x, y)], ..Default::default() };
                });
            }
            return Ok(false);
        }
        if paint.active_utility=="selectWand"&&!paint2d_selection(scene).is_empty(){
            let intent=with_raster_host_mut(&scene.host_id,|host|host.pixel_selection_intent(&[[sx,sy]])).flatten();
            if let Some(intent)=intent{PAINT2D_PIXEL_CANDIDATES.with(|cell|cell.borrow_mut().insert(scene.host_id.clone(),Paint2dPixelCandidate {utility:paint.active_utility.clone(),intent,method:"wand".into(),mode:paint2d_pixel_merge_mode(shift,ctrl_or_meta,paint.selection_merge.as_deref()).into(),path:String::new(),cursor:0,submitted:None,progress:(0,0)}));}
            return Ok(true);
        }
        let committed = method.and_then(|method| {
            let marquee = with_paint2d_marquee(&scene.host_id, |marquee| {
                let snapshot = marquee.clone();
                *marquee = Paint2dMarquee::default();
                snapshot
            });
            marquee.active.then(|| paint2d_marquee_path(&marquee, method == "lasso", (x, y)))
        });
        if let Some((points, crossing)) = committed {
            let selected = paint2d_selection(scene);
            let pixel_selection = paint.active_utility != "selectLayers" && !selected.is_empty();
            let merge = if pixel_selection {
                paint2d_pixel_merge_mode(shift, ctrl_or_meta, paint.selection_merge.as_deref())
            } else {
                paint2d_merge_mode(shift, ctrl_or_meta)
            };
            let local: Vec<[f64; 2]> = points.iter().map(|point| [f64::from(point[0] - inner.x), f64::from(point[1] - inner.y)]).collect();
            if pixel_selection {
                let intent=with_raster_host_mut(&scene.host_id,|host|host.pixel_selection_intent(&local)).flatten();
                if let Some(intent)=intent{PAINT2D_PIXEL_CANDIDATES.with(|cell|cell.borrow_mut().insert(scene.host_id.clone(),Paint2dPixelCandidate {utility:paint.active_utility.clone(),intent,method:method.unwrap_or("rectangle").into(),mode:merge.into(),path:String::new(),cursor:0,submitted:None,progress:(0,0)}));}
                return Ok(true);
            }
            let query = json!({ "points": local.iter().map(|point| json!({ "x": point[0], "y": point[1] })).collect::<Vec<_>>(), "crossing": crossing }).to_string();
            let hits: Vec<String> = with_raster_host_mut(&scene.host_id, |host| host.marquee_hits_json(&query).ok()).flatten().and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok()).unwrap_or_default();
            let ids = paint2d_merge_ids(merge, &selected, &hits);
            let targets = interaction_targets_json(PAINT2D_LAYER_GRANULARITY, &ids);
            let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "interactionSelect", "domainId", PAINT2D_INTERACTION_DOMAIN, "targets", &targets, "merge", merge, "method", "pick"])?;
            let mut batch = input.reserve_actions(1, bytes)?;
            write_interaction_select(&mut batch, &scene.controller_id, PAINT2D_INTERACTION_DOMAIN, &targets, merge)?;
            batch.publish()?;
            return Ok(true);
        }
        let merge = paint2d_merge_mode(shift, ctrl_or_meta);
        let Some(hit) = paint2d_pick_layer(&scene.host_id, sx, sy) else {
            return Ok(false);
        };
        let ids = paint2d_merge_ids(merge, &paint2d_selection(scene), std::slice::from_ref(&hit));
        let targets = interaction_targets_json(PAINT2D_LAYER_GRANULARITY, &ids);
        let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "interactionSelect", "domainId", PAINT2D_INTERACTION_DOMAIN, "targets", &targets, "merge", merge, "method", "pick"])?;
        let mut batch = input.reserve_actions(1, bytes)?;
        write_interaction_select(&mut batch, &scene.controller_id, PAINT2D_INTERACTION_DOMAIN, &targets, merge)?;
        batch.publish()?;
        return Ok(true);
    }
    if button == 0 && PAINT2D_PIXEL_CANDIDATES.with(|cell|cell.borrow().contains_key(&scene.host_id)){return Ok(false);}
    let flushed = flush_paint2d_edit(scene, input)?;
    let Some(camera) = with_raster_host_mut(&scene.host_id, |host| {
        if down {
            host.pointer_down_screen(sx, sy, button.max(0) as u8);
        } else {
            host.pointer_up_screen(sx, sy);
        }
        engine_camera_from_json(&host.camera_json())
    })
    .flatten() else {
        return Ok(flushed);
    };
    if flush_paint2d_edit(scene, input)? || down {
        return Ok(true);
    }
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setCamera", "surfaceId", &scene.surface_id, "windowId", window_id, "camera", "x", "y", "zoom"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    write_surface_camera(&mut batch, scene, Some(window_id), camera)?;
    batch.publish()?;
    Ok(true)
}

/** 👆️ Publishes the selection a move-tool pick asks for, and takes it. */
fn flush_paint2d_selection(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(ids) = with_raster_host_mut(&scene.host_id, |host| host.selection_edit().map(<[String]>::to_vec)).flatten() else {
        return Ok(false);
    };
    let merge = paint2d_merge_mode(false, false);
    let targets = interaction_targets_json(PAINT2D_LAYER_GRANULARITY, &ids);
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "interactionSelect", "domainId", PAINT2D_INTERACTION_DOMAIN, "targets", &targets, "merge", merge, "method", "pick"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    write_interaction_select(&mut batch, &scene.controller_id, PAINT2D_INTERACTION_DOMAIN, &targets, merge)?;
    batch.publish()?;
    with_raster_host_mut(&scene.host_id, |host| host.take_selection_edit());
    Ok(true)
}

thread_local! { static PAINT2D_LOST_STROKES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

/// 📉️ How many finished strokes paint-2d surfaces lost since the last call, for the shell to tell the person.
pub fn take_paint2d_lost_strokes() -> usize {
    PAINT2D_LOST_STROKES.with(std::cell::Cell::take)
}

/// 🏷️ The press a dispatch decides, for the shell to report back when it is turned down: `gesture` or `press`, unless it
/// is a stream tick or an abort.
pub fn paint2d_decided_press(action: &ActionDescriptor) -> Option<String> {
    use semio_framework_value::DslValue;
    let Some(DslValue::Object(fields)) = action.args.as_ref() else { return None };
    let text = |name: &str| fields.iter().find_map(|(key, value)| match value {
        DslValue::String(value) if key == name => Some(value.as_str()),
        _ => None,
    });
    if matches!(text("phase"), Some("stream" | "abort")) {
        return None;
    }
    text("press").map(str::to_owned)
}

/// 📵️ Gives the turned down dispatch of `press` to the surface that sent it.
pub fn reject_paint2d_press(press: &str) {
    ENGINE_SURFACES.with(|cell| {
        for host in cell.borrow_mut().slots.iter_mut().filter_map(|slot| slot.value.as_mut()?.raster_host.as_mut()) {
            host.reject_press(press);
        }
    });
}

/// 📮️ The per-frame pass of a surface: dispatches what its host has pending without any input, a failed edit sent again,
/// and collects the strokes it lost.
pub fn advance_paint2d_edits_into(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) {
    let _retried_next_frame_or_counted_lost = flush_paint2d_edit(scene, input);
    if let Some(lost) = with_raster_host_mut(&scene.host_id, |host| host.take_lost_strokes()) {
        PAINT2D_LOST_STROKES.with(|total| total.set(total.get() + lost));
    }
}

/** 🖌️ Publishes the raster host's pending paint-2d edit, if any, and takes it: `true` when one was published.
 *
 * @see [`write_paint2d_edit`] */
fn flush_paint2d_edit(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let transformed = flush_paint2d_selection(scene, input)? | flush_paint2d_transform(scene, input)? | flush_paint2d_content(scene, input)?;
    let Some(edit) = with_raster_host_mut(&scene.host_id, |host| host.paint_edit().cloned()).flatten() else {
        return Ok(transformed);
    };
    let published = write_paint2d_edit(scene, &edit, input);
    if !matches!(published, Err(semio_ui_action::BoundedActionFault::ItemCredits | semio_ui_action::BoundedActionFault::ByteCredits)) {
        with_raster_host_mut(&scene.host_id, |host| {
            host.take_paint_edit();
            if published.is_err() {
                host.forget_press(&edit.press);
            }
        });
    }
    published?;
    Ok(true)
}

/** 🔤️ Publishes what the text or shape tool asked for, and takes it: `beginTextEdit{id}` or
 * `addShapeLayer{shape,x1,y1,x2,y2,xs,ys}` in canvas coordinates. */
fn flush_paint2d_content(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    use semio_framework_surface::paint::ContentEdit;
    let Some(edit) = with_raster_host_mut(&scene.host_id, |host| host.content_edit().cloned()).flatten() else {
        return Ok(false);
    };
    let (action, mut fields) = match &edit {
        ContentEdit::BeginText { id } => ("beginTextEdit", vec!["id", id.as_str()]),
        ContentEdit::AddShape { shape, .. } => ("addShapeLayer", vec!["shape", *shape, "x1", "y1", "x2", "y2", "xs", "ys"]),
    };
    fields.extend([scene.controller_id.as_str(), action, "surfaceId", scene.surface_id.as_str()]);
    let bytes = semio_ui_action::checked_action_string_bytes(&fields)?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, action, bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), &scene.surface_id)?;
        match &edit {
            ContentEdit::BeginText { id } => builder.string(Some("id"), id)?,
            ContentEdit::AddShape { shape, start, end } => {
                builder.string(Some("shape"), shape)?;
                for (key, value) in [("x1", start[0]), ("y1", start[1]), ("x2", end[0]), ("y2", end[1])] {
                    builder.number(Some(key), value)?;
                }
                for key in ["xs", "ys"] {
                    builder.begin_array(Some(key))?;
                    builder.end_container()?;
                }
            }
        }
        builder.end_container()
    })?;
    batch.publish()?;
    with_raster_host_mut(&scene.host_id, |host| host.take_content_edit());
    Ok(true)
}

/** 📏️ Publishes the guide a ruler drag created, moved or removed, and takes it: `addGuide{axis,value}`,
 * `moveGuide{index,value}` or `removeGuide{index}`. */
fn flush_paint2d_guide(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    use semio_framework_surface::paint::GuideEdit;
    let Some(edit) = with_raster_host_mut(&scene.host_id, |host| host.take_guide_edit()).flatten() else {
        return Ok(());
    };
    let (action, axis, index, position) = match edit {
        GuideEdit::Add { axis, position } => ("addGuide", Some(axis.name()), None, Some(position)),
        GuideEdit::Move { index, position } => ("moveGuide", None, Some(index), Some(position)),
        GuideEdit::Remove { index } => ("removeGuide", None, Some(index), None),
    };
    let mut fields = vec![scene.controller_id.as_str(), action, "surfaceId", scene.surface_id.as_str()];
    fields.extend(axis.into_iter().flat_map(|axis| ["axis", axis]));
    fields.extend(index.map(|_| "index"));
    fields.extend(position.map(|_| "value"));
    let bytes = semio_ui_action::checked_action_string_bytes(&fields)?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, action, bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), &scene.surface_id)?;
        if let Some(axis) = axis {
            builder.string(Some("axis"), axis)?;
        }
        if let Some(index) = index {
            builder.number(Some("index"), index as f64)?;
        }
        if let Some(position) = position {
            builder.number(Some("value"), position)?;
        }
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(())
}

/** 🕹️ The modifier keys the move, free transform and crop tools read during a pointer gesture. */
/// 🖊️ Hands the surface the pen pressure of the pointer event about to be routed.
pub fn paint2d_pointer_pressure(surface_id: &str, pressure: Option<f32>) {
    with_raster_host_mut(surface_id, |host| host.set_pointer_pressure(pressure));
}

pub fn paint2d_pointer_modifiers(surface_id: &str, shift: bool, ctrl: bool, alt: bool) {
    with_raster_host_mut(surface_id, |host| host.set_pointer_modifiers(shift, ctrl, alt));
}

/** 🕹️ Publishes the committed transform, nudge or crop, if any, and takes it. */
fn flush_paint2d_transform(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(edit) = with_raster_host_mut(&scene.host_id, |host| host.transform_edit().cloned()).flatten() else {
        return Ok(false);
    };
    write_paint2d_transform(scene, &edit, input)?;
    with_raster_host_mut(&scene.host_id, |host| host.take_transform_edit());
    Ok(true)
}

/** 🕹️ `transformLayer{layerId,controls}`, `transformSelection{layerId,target,controls,filter}`, `nudgeLayer{layerId,dx,dy}` or `cropCanvas{x,y,width,height}`. */
fn write_paint2d_transform(scene: &UiComponentSceneNode, edit: &semio_framework_surface::paint::TransformEdit, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    use semio_framework_surface::paint::TransformEdit;
    const CONTROL_KEYS: [&str; 13] = ["controls", "pivotX", "pivotY", "translateX", "translateY", "scaleX", "scaleY", "rotationDegrees", "skewXDegrees", "skewYDegrees", "flipHorizontal", "flipVertical", "constrainProportions"];
    let mut fields = vec![scene.controller_id.as_str(), edit.action(), "surfaceId", scene.surface_id.as_str()];
    match edit {
        TransformEdit::Layer { layer_id, .. } => {
            fields.extend(["layerId", layer_id.as_str()]);
            fields.extend(CONTROL_KEYS);
        }
        TransformEdit::Selection { layer_id, target, filter, .. } => {
            fields.extend(["layerId", layer_id.as_str(), "target", target.name(), "filter", filter]);
            fields.extend(CONTROL_KEYS);
        }
        TransformEdit::Nudge { layer_id, .. } => fields.extend(["layerId", layer_id.as_str(), "dx", "dy"]),
        TransformEdit::Crop { .. } => fields.extend(["x", "y", "width", "height"]),
    }
    let bytes = semio_ui_action::checked_action_string_bytes(&fields)?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, edit.action(), bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), &scene.surface_id)?;
        let controls = match edit {
            TransformEdit::Layer { layer_id, controls } => {
                builder.string(Some("layerId"), layer_id)?;
                Some(controls)
            }
            TransformEdit::Selection { layer_id, target, controls, filter } => {
                builder.string(Some("layerId"), layer_id)?;
                builder.string(Some("target"), target.name())?;
                builder.string(Some("filter"), filter)?;
                Some(controls)
            }
            TransformEdit::Nudge { layer_id, dx, dy } => {
                builder.string(Some("layerId"), layer_id)?;
                builder.number(Some("dx"), *dx)?;
                builder.number(Some("dy"), *dy)?;
                None
            }
            TransformEdit::Crop { x, y, width, height } => {
                for (key, value) in [("x", x), ("y", y), ("width", width), ("height", height)] {
                    builder.number(Some(key), *value)?;
                }
                None
            }
        };
        if let Some(c) = controls {
            builder.begin_object(Some("controls"))?;
            for (key, value) in [("pivotX", c.pivot_x), ("pivotY", c.pivot_y), ("translateX", c.translate_x), ("translateY", c.translate_y), ("scaleX", c.scale_x), ("scaleY", c.scale_y), ("rotationDegrees", c.rotation_degrees), ("skewXDegrees", c.skew_x_degrees), ("skewYDegrees", c.skew_y_degrees)] {
                builder.number(Some(key), value)?;
            }
            for (key, value) in [("flipHorizontal", c.flip_horizontal), ("flipVertical", c.flip_vertical), ("constrainProportions", c.constrain_proportions)] {
                builder.boolean(Some(key), value)?;
            }
            builder.end_container()?;
        }
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(())
}

/** 🖌️ Publishes one paint-2d edit intent exactly as React's `Paint2dHost` dispatches it: a stroke as `paintStroke`
 * `{ surfaceId, layerId, tool, xs, ys }` — with `phase` (`stream` | `commit` | `abort` and its `reason`) and `gesture` when
 * it streams — a bucket or magic eraser click as `fillRegion` or `magicErase` `{ surfaceId, layerId, x, y }`, a clone, heal, smudge, dodge or burn stroke as
 * `retouchStroke` `{ surfaceId, layerId, kind, offsetX, offsetY, range, xs, ys }` and a gradient drag as `paintGradient`
 * `{ surfaceId, layerId, shape, startX, startY, endX, endY, dither }`, all in the layer image's pixels; the editor reads
 * brush, colour, tolerance, target and selection from its session.
 *
 * Every edit carries the id of its gesture, as `gesture` on a `paintStroke` and as `press` otherwise, which the guest's
 * press ledger names.
 *
 * @see `🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx` — `pick`/`up`/`move` */
fn write_paint2d_edit(scene: &UiComponentSceneNode, edit: &semio_framework_surface::paint::PaintEditCommand, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    use semio_framework_surface::paint::EditParams;
    let action = edit.action();
    let fill = action == "fillRegion" || action == "magicErase";
    let path = match edit.params {
        EditParams::Retouch { .. } => semio_framework_surface::paint::encode_path(&edit.points.iter().map(|point| [(point[0] * 16.0).round() as i32, (point[1] * 16.0).round() as i32]).collect::<Vec<_>>()),
        _ => Vec::new(),
    };
    let mut fields = vec![scene.controller_id.as_str(), action, "surfaceId", scene.surface_id.as_str(), "layerId", edit.layer_id.as_str()];
    match edit.params {
        EditParams::Gradient { radial, .. } => fields.extend(["shape", if radial { "radial" } else { "linear" }, "startX", "startY", "endX", "endY", "dither"]),
        EditParams::Retouch { range, .. } => {
            fields.extend(["kind", edit.tool, "offsetX", "offsetY", "range", range, "xs", "ys", "path"]);
            fields.extend(path.iter().map(String::as_str));
        }
        EditParams::None if fill => fields.extend(["x", "y"]),
        EditParams::None => {
            fields.extend(["tool", edit.tool, "xs", "ys"]);
            fields.extend(edit.pressures.iter().any(|pressure| *pressure != 255).then_some("ps"));
        }
    }
    fields.extend(edit.phase.into_iter().flat_map(|phase| ["phase", phase]));
    fields.extend(edit.reason.into_iter().flat_map(|reason| ["reason", reason]));
    fields.extend(["press", edit.press.as_str()]);
    let bytes = semio_ui_action::checked_action_string_bytes(&fields)?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, action, bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), &scene.surface_id)?;
        builder.string(Some("layerId"), &edit.layer_id)?;
        match (edit.params, edit.points.as_slice()) {
            (EditParams::Gradient { radial, dither }, [start, end, ..]) => {
                builder.string(Some("shape"), if radial { "radial" } else { "linear" })?;
                for (key, value) in [("startX", start[0]), ("startY", start[1]), ("endX", end[0]), ("endY", end[1])] {
                    builder.number(Some(key), value)?;
                }
                builder.boolean(Some("dither"), dither)?;
            }
            (EditParams::Gradient { .. }, _) => {}
            (EditParams::None, [point, ..]) if fill => {
                builder.number(Some("x"), point[0])?;
                builder.number(Some("y"), point[1])?;
            }
            (params, points) => {
                if let EditParams::Retouch { offset, range } = params {
                    builder.string(Some("kind"), edit.tool)?;
                    builder.number(Some("offsetX"), f64::from(offset[0]))?;
                    builder.number(Some("offsetY"), f64::from(offset[1]))?;
                    builder.string(Some("range"), range)?;
                } else {
                    builder.string(Some("tool"), edit.tool)?;
                }
                for (key, axis) in [("xs", 0), ("ys", 1)] {
                    builder.begin_array(Some(key))?;
                    if path.is_empty() {
                        for point in points {
                            builder.number(None, point[axis])?;
                        }
                    }
                    builder.end_container()?;
                }
                if !path.is_empty() {
                    builder.begin_array(Some("path"))?;
                    for page in &path {
                        builder.string(None, page)?;
                    }
                    builder.end_container()?;
                }
                if matches!(params, EditParams::None) && edit.pressures.iter().any(|pressure| *pressure != 255) {
                    builder.begin_array(Some("ps"))?;
                    for pressure in &edit.pressures {
                        builder.number(None, f64::from(*pressure) / 255.0)?;
                    }
                    builder.end_container()?;
                }
                for (key, value) in [("phase", edit.phase), ("reason", edit.reason)] {
                    if let Some(value) = value {
                        builder.string(Some(key), value)?;
                    }
                }
            }
        }
        builder.string(Some(press), &edit.press)?;
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(())
}

/** 🖱️ One paint-2d pointer move: a hover pick under a selection utility, a live brush stroke plus
 * `setCamera` republish otherwise.
 *
 * @see `🧱️elements/🖌️Paint2dHost/🟦️.tsx` — `onPointerMove` */
/// 🧭️ Navigator pan publishes its own camera; a primary drag recenters the linked Composite.
///
/// 🖱️ The armed gesture becomes a marquee once the pointer clears the threshold, and the lasso
/// accumulates its path — `onPointerMove`'s marquee branch (`🖌️Paint2dHost/🟦️.tsx:466-475`).
pub fn paint2d_pointer_move_into(scene: &UiComponentSceneNode, window_id: &str, inner: Rect, x: f32, y: f32, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(paint) = scene.paint_2d.as_ref() else {
        return Ok(false);
    };
    if paint.view_mode == "navigator" || paint.view_mode == "viewer" {
        let panning = with_paint2d_marquee(&scene.host_id, |marquee| marquee.pan_last.is_some());
        if !panning { return Ok(false); }
        return Ok(with_raster_host_mut(&scene.host_id, |host| host.pointer_move_screen(f64::from(x - inner.x), f64::from(y - inner.y))).is_some());
    }
    let sx = f64::from(x - inner.x);
    let sy = f64::from(y - inner.y);
    if with_raster_host_mut(&scene.host_id, |host| host.guide_pointer_move(sx, sy)).unwrap_or(false) {
        return Ok(true);
    }
    let panning = with_paint2d_marquee(&scene.host_id, |marquee| marquee.pan_last.is_some());
    if !panning && paint2d_selection_utility(&paint.active_utility) {
        if let Some(method) = paint2d_selection_method(&paint.active_utility) {
            with_paint2d_marquee(&scene.host_id, |marquee| {
                if !marquee.tracking {
                    return;
                }
                let distance = ((x - marquee.start.0).powi(2) + (y - marquee.start.1).powi(2)).sqrt();
                if !marquee.active && distance >= PAINT2D_MARQUEE_THRESHOLD_PX {
                    marquee.active = true;
                }
                if marquee.active && method == "lasso" && marquee.points.len()<4095 && marquee.points.last().copied() != Some((x, y)) {
                    marquee.points.push((x, y));
                }
            });
        }
        let hit = paint2d_pick_layer(&scene.host_id, sx, sy);
        if hit.as_deref() == paint.hovered_id.as_deref() {
            return Ok(false);
        }
        let targets = interaction_targets_json(PAINT2D_LAYER_GRANULARITY, hit.as_slice());
        let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "interactionHover", "domainId", PAINT2D_INTERACTION_DOMAIN, "channel", "pointer", "targets", &targets])?;
        let mut batch = input.reserve_actions(1, bytes)?;
        write_interaction_hover(&mut batch, &scene.controller_id, PAINT2D_INTERACTION_DOMAIN, &targets)?;
        batch.publish()?;
        return Ok(true);
    }
    let Some(camera) = with_raster_host_mut(&scene.host_id, |host| {
        host.pointer_move_screen(sx, sy);
        engine_camera_from_json(&host.camera_json())
    })
    .flatten() else {
        return Ok(false);
    };
    let streamed = flush_paint2d_edit(scene, input)?;
    if engine_camera_from_json(&paint.camera_json) == Some(camera) {
        return Ok(streamed);
    }
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setCamera", "surfaceId", &scene.surface_id, "windowId", window_id, "camera", "x", "y", "zoom"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    write_surface_camera(&mut batch, scene, Some(window_id), camera)?;
    batch.publish()?;
    Ok(true)
}

pub fn paint2d_pointer_cancel_into(surface_id: &str) -> bool {
    with_paint2d_marquee(surface_id, |marquee| *marquee = Paint2dMarquee::default());
    cancel_paint2d_pixel_selection(surface_id);
    with_raster_host_mut(surface_id, |host| {
        host.guide_pointer_cancel();
        host.pointer_cancel_screen()
    })
    .is_some()
}

/** 🎡️ One paint-2d wheel notch — the host owns the zoom-at-cursor math and the resulting camera is
 * republished, matching React's `onWheel`.
 *
 * @see `🧱️elements/🖌️Paint2dHost/🟦️.tsx` — `onWheel` */
pub fn paint2d_wheel_into(scene: &UiComponentSceneNode, window_id: &str, inner: Rect, x: f32, y: f32, delta: f32, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    if scene.paint_2d.is_none() { return Ok(false); }
    let sx = f64::from(x - inner.x);
    let sy = f64::from(y - inner.y);
    let camera = with_raster_host_mut(&scene.host_id, |host| {
        host.wheel_screen(sx, sy, f64::from(delta));
        engine_camera_from_json(&host.camera_json())
    }).flatten();
    let Some(camera) = camera else {
        return Ok(false);
    };
    let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setCamera", "surfaceId", &scene.surface_id, "windowId", window_id, "camera", "x", "y", "zoom"])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    write_surface_camera(&mut batch, scene, Some(window_id), camera)?;
    batch.publish()?;
    Ok(true)
}

/** ⌨️ One key press on a focused paint-2d surface — the pixel cursor, stamp, keyboard marquee and camera keys of React's `keyboardPaint`. The cursor announcement is read back from the host's [`semio_framework_surface::paint::PixelKeyboard`]. Returns whether the surface took the key.
 *
 * @see `🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx` — `keyboardPaint` */
pub fn paint2d_key_into(scene: &UiComponentSceneNode, window_id: &str, key: PixelKeyInput<'_>, locale: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(paint) = scene.paint_2d.as_ref() else { return Ok(false) };
    if paint.view_mode == "navigator" || paint.view_mode == "viewer" {
        if key.ctrl || key.meta || key.alt { return Ok(false); }
        let Some((x, y, zoom)) = with_raster_host_mut(&scene.host_id, |host| engine_camera_from_json(&host.camera_json())).flatten() else { return Ok(false); };
        if key.key == "Enter" && paint.view_mode == "navigator" {
            let Some(target) = paint.composite_window_id.as_deref() else { return Ok(false); };
            return if key.repeat { Ok(true) } else { publish_recenter_composite(scene, window_id, target, x, y, input) };
        }
        let Some([x, y, zoom]) = semio_framework_surface::paint::keyboard_camera_step([x, y, zoom], key.key, 40.0) else { return Ok(false); };
        with_raster_host_mut(&scene.host_id, |host| host.set_camera(x, y, zoom));
        let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setCamera", "surfaceId", &scene.surface_id, "windowId", window_id, "camera", "x", "y", "zoom"])?;
        let mut batch = input.reserve_actions(1, bytes)?;
        write_surface_camera(&mut batch, scene, Some(window_id), (x, y, zoom))?;
        batch.publish()?;
        return Ok(true);
    }
    if !(key.ctrl || key.meta || key.alt) && matches!(key.key, "[" | "]") {
        let size = (paint.brush_size + if key.key == "[" { -1.0 } else { 1.0 }).clamp(1.0, 2048.0);
        return publish_brush_size(scene, window_id, size, input);
    }
    if let Some(handled) = chips::chip_key(scene, &key, locale, input)? {
        return Ok(handled);
    }
    let ready = !PAINT2D_PIXEL_CANDIDATES.with(|cell| cell.borrow().contains_key(&scene.host_id));
    let Some(outcome) = with_raster_host_mut(&scene.host_id, |host| host.pixel_key_down(&key, locale, ready)) else { return Ok(false) };
    use semio_framework_surface::paint::PixelKeyOutcome;
    match outcome {
        PixelKeyOutcome::Ignored => Ok(false),
        PixelKeyOutcome::Consumed => Ok(true),
        PixelKeyOutcome::Camera(camera) => {
            let bytes = semio_ui_action::checked_action_string_bytes(&[&scene.controller_id, "setCamera", "surfaceId", &scene.surface_id, "windowId", window_id, "camera", "x", "y", "zoom"])?;
            let mut batch = input.reserve_actions(1, bytes)?;
            write_surface_camera(&mut batch, scene, Some(window_id), (camera[0], camera[1], camera[2]))?;
            batch.publish()?;
            Ok(true)
        }
        PixelKeyOutcome::Edit => flush_paint2d_edit(scene, input).map(|_| true),
        PixelKeyOutcome::Sample(color) => publish_sample_color(scene, window_id, color, input),
        PixelKeyOutcome::SampleMask(value) => publish_mask_value(scene, window_id, value, input),
        PixelKeyOutcome::Select { method, path } => {
            let intent = with_raster_host_mut(&scene.host_id, |host| host.pixel_selection_intent_local(&path)).flatten();
            if let (Some(intent), Some(paint)) = (intent, scene.paint_2d.as_ref()) {
                PAINT2D_PIXEL_CANDIDATES.with(|cell| cell.borrow_mut().insert(scene.host_id.clone(), Paint2dPixelCandidate { utility: paint.active_utility.clone(), intent, method: method.into(), mode: paint2d_pixel_merge_mode(false, false, paint.selection_merge.as_deref()).into(), path: String::new(), cursor: 0, submitted: None, progress: (0, 0) }));
            }
            Ok(true)
        }
    }
}

/// 📣️ The live-region text of a paint-2d surface's pixel cursor, empty until the keyboard moved it.
pub fn paint2d_keyboard_announcement(surface_id: &str) -> String {
    ENGINE_SURFACES.with(|cell| cell.borrow().get(surface_id).and_then(|entry| entry.raster_host.as_ref()).map(|host| host.keyboard().announcement.clone()).unwrap_or_default())
}

/// 📣️ Every paint-2d surface with a pending pixel-cursor announcement, ordered by surface id: the polite live-region nodes the shell projects.
pub fn paint2d_keyboard_announcements() -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = ENGINE_SURFACES.with(|cell| cell.borrow().slots.iter().filter_map(|slot| Some((slot.id.as_ref()?.as_str().to_string(), slot.value.as_ref()?.raster_host.as_ref()?.keyboard().announcement.clone()))).filter(|(_, text)| !text.is_empty()).collect());
    rows.sort();
    rows
}
//#endregion Paint2d