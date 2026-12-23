//! 🖼️ Layout play app — shared canvas-scene chrome. Helpers with more than one taxonomy consumer (both windows'
//! `render()` call `canvas_layers`; `page_or_first` is also reached by the pointer commands' hit-testing) live here rather
//! than in the artifact engine, because artifacts must never depend on apps. They take only the minimal inputs they read
//! (page id, camera, `CanvasChrome`), never one window kind's config record.

use crate::config::LayoutConfig;
use crate::modes::edit::tools::{select, transform};
use crate::modes::edit::windows::blueprint::transient::LayoutWindowTransient;
use crate::LayoutInteractionSnapshot;
use semio_s_artifact_layout_layout_engine::scene::layout_engine_and_views::build_interactive_display_list;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{LayoutCamera, LayoutDropPreviewState, Page};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::create_layer::CreateLayer;
use serde_json::{json, Value};

#[path = "🔲️marquee/🦀️.rs"]
pub mod marquee;
#[path = "🧲️snap/🦀️.rs"]
pub mod snap;
#[path = "🖐️gesture/🦀️.rs"]
pub mod gesture;
use semio_s_artifact_layout_layout_engine::scene::canvas_layers::{rect_segments, chrome_layer, drop_preview_fill, display_list_to_host_layers, CanvasChrome, LAYOUT_DROP_PREVIEW_WIDTH, LAYOUT_DROP_PREVIEW_HEIGHT};
use crate::modes::edit::windows::pan;

//#region 🔖️ActivePage
/// 🪟️ What the shared canvas helpers read from one canvas window: its active page id, its camera and the chrome layers its options switch on.
pub struct CanvasWindow<'a> {
    pub page_id: &'a str,
    pub camera: &'a LayoutCamera,
    pub chrome: CanvasChrome,
    pub rulers: bool,
    pub framing: &'a crate::modes::edit::windows::config_record::LayoutFraming,
    pub notice: &'a [String],
}

/// 🗂️ The page `page_id` names, falling back to the document's first page when it no longer resolves.
pub fn page_or_first<'a>(doc: &'a LayoutSnapshot, page_id: &str) -> Option<&'a Page> {
    doc.pages.iter().find(|page| page.id == page_id).or_else(|| doc.pages.first())
}

/// 🧱️ The layer new frames of `page` join: its first unlocked layer, or a `CreateLayer` pushed onto `mutations` for a layerless page; `None` when every layer is locked.
pub fn owning_layer(page: &Page, mutations: &mut Vec<LayoutMutation>) -> Option<String> {
    if page.layers.is_empty() {
        let id = "layer-1".to_string();
        mutations.push(LayoutMutation::CreateLayer(CreateLayer { page_id: page.id.clone(), id: id.clone(), name: "Layer".into(), index: None }));
        return Some(id);
    }
    page.layers.iter().find(|layer| !layer.locked).map(|layer| layer.id.clone())
}

/// 🪟️ The active page id of an exact Blueprint or Preview window snapshot; `None` for any other window kind.
pub fn window_active_page_id(window: &semio_plugin::WindowConfigSnapshot) -> Option<&str> {
    use crate::modes::edit::windows::{blueprint, preview};
    match window.window_kind_id() {
        blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT => window.get::<blueprint::config::LayoutBlueprintWindowConfigOwner>().map(|config| config.active_page_id.as_str()),
        preview::LAYOUT_PLAY_WINDOW_PREVIEW => window.get::<preview::config::LayoutPreviewWindowConfigOwner>().map(|config| config.active_page_id.as_str()),
        _ => None,
    }
}

/// 🪟️ The active page id of the addressed window snapshot, the default page id for a window that owns none.
pub fn window_page_id(window: Option<&semio_plugin::WindowConfigSnapshot>) -> &str {
    window.and_then(window_active_page_id).unwrap_or(crate::modes::edit::windows::config_record::DEFAULT_PAGE_ID)
}

/// 🪟️ The framing revision of an exact Blueprint or Preview window snapshot; `None` for any other window kind.
pub fn window_framing_revision(window: &semio_plugin::WindowConfigSnapshot) -> Option<u32> {
    use crate::modes::edit::windows::{blueprint, preview};
    match window.window_kind_id() {
        blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT => window.get::<blueprint::config::LayoutBlueprintWindowConfigOwner>().map(|config| config.framing.revision),
        preview::LAYOUT_PLAY_WINDOW_PREVIEW => window.get::<preview::config::LayoutPreviewWindowConfigOwner>().map(|config| config.framing.revision),
        _ => None,
    }
}
//#endregion 🔖️ActivePage

//#region 🔖️CanvasScene
/// 🧭️ The `meta:gumball` layer of the Transform tool: pivot = the centroid of the selected frame centres on the
/// active page — the very pivot the transform tool records for a turn or scaling, so the overlay's screen math and the
/// leaf agree. The app config's handle flags go to the host in `config` and a gumball with no armed handle is omitted, so a disarmed handle is neither drawn nor hit-testable. The page IS the layer space (no `modelToLayer`), and `liveDispatch` asks both hosts to stream the gesture
/// (`phase` stream/commit/abort): the Blueprint window previews the open transaction from its transient
/// (`📐️Canvas2dHost/🧬️schema/🔣️gumball-meta`).
fn gumball_layers(doc: &LayoutSnapshot, app: &LayoutConfig, page_id: &str, interaction: &LayoutInteractionSnapshot, active_tool: &str, blueprint: bool, preview:Option<&semio_s_artifact_layout_layout_model::FrameBoundsPreview>) -> Vec<Value> {
    if active_tool == pan::UTILITY_ID {
        return vec![json!({ "id": "meta:utility", "role": "meta", "utility": pan::HOST_PAN_TOKEN })];
    }
    if !blueprint {
        return Vec::new();
    }
    let tool = if active_tool.is_empty() { select::TOOL_ID } else { active_tool };
    let mut layers = vec![json!({ "id": "meta:utility", "role": "meta", "utility": tool })];
    if tool != transform::TOOL_ID {
        return layers;
    }
    if !app.any_transform_handle() {
        return layers;
    }
    let Some(page) = page_or_first(doc, page_id) else { return layers };
    let selected:std::collections::HashSet<_>=interaction.ids.iter().map(String::as_str).collect();
    let page_index=preview.and_then(|_|doc.pages.iter().position(|candidate|std::ptr::eq(candidate,page)));
    let (x,y,count,bodies)=page.frames.iter().enumerate().filter(|(_,frame)|selected.contains(frame.id())).fold(
        (0.0,0.0,0usize,Vec::new()),|(x,y,count,mut bodies),(index,frame)|{
            let bounds=preview.zip(page_index).and_then(|(preview,page)|preview.bounds(doc,page,index)).unwrap_or_else(||frame.bounds());
            bodies.push([bounds.x,bounds.y,bounds.width,bounds.height]);
            let (cx,cy)=semio_s_artifact_layout_layout_diff::layout_frame_centre(bounds);
            (x+cx,y+cy,count+1,bodies)
        }
    );
    if count==0 { return layers; }
    let pivot=[x/count as f64,y/count as f64];
    layers.push(json!({
        "id": "meta:gumball",
        "role": "meta",
        "gumball": {
            "active": true,
            "liveDispatch": true,
            "gestureActions": { "translate": "streamTranslateSelection", "rotate": "streamRotateSelection", "scale": "streamScaleSelection", "abort": "abortTransform" },
            "pivotLayer": pivot,
            "bodies": bodies,
            "selectionIds": interaction.ids,
            "config": app.gumball_host_config()
        }
    }));
    layers
}

/// 🖼️ Builds the host canvas-2d layer JSON of one canvas window — the single shared render path both
/// `🎭️modes/✏️edit/🪟️windows/📐️blueprint` (which owns a transient) and `…/👁️preview` (which owns none) call.
pub fn canvas_layers(doc: &LayoutSnapshot, app: &LayoutConfig, window: &CanvasWindow<'_>, transient: Option<&LayoutWindowTransient>, interaction: &LayoutInteractionSnapshot, active_tool: &str) -> String {
    let page = match page_or_first(doc, window.page_id) {
        Some(page) => page,
        None => return "[]".into(),
    };
    let blueprint = transient.is_some();
    let camera = window.camera;
    let preview = transient.and_then(|transient| provisional_bounds(doc, transient));
    let selected = transient.map_or_else(|| interaction.ids.clone(), |transient| shown_selection(doc, page, transient, &interaction.ids));
    let list = build_interactive_display_list(doc, page, &page.id, &selected, interaction.hovered_id(), blueprint, camera.x, camera.y, camera.zoom, preview.as_ref());
    let mut layers = display_list_to_host_layers(&list, blueprint, window.chrome, transient.map_or(&LayoutDropPreviewState::default(), |transient| &transient.drop_preview));
    layers.extend(gumball_layers(doc, app, window.page_id, interaction, active_tool, blueprint, preview.as_ref()));
    if let Some(transient) = transient {
        arm_gestures(&mut layers, window, transient);
        layers.extend(gesture_layers(doc, page, window, transient, &selected, active_tool));
    }
    layers.extend(notice_layers(window.notice));
    serde_json::to_string(&layers).unwrap_or_else(|_| "[]".into())
}
//#endregion 🔖️CanvasScene


/// 👁️ The provisional frame bounds of the window's pointer gesture, else of its transform-tool gesture.
fn provisional_bounds(doc: &LayoutSnapshot, transient: &LayoutWindowTransient) -> Option<semio_s_artifact_layout_layout_model::FrameBoundsPreview> {
    match transient.pointer.as_deref() {
        Some(pointer) => gesture::preview(doc, pointer),
        None => transient.transform_tool.as_deref().and_then(|tool| transform::layout_transform_tool_preview(doc, tool)),
    }
}

/// 👻️ The frames of `page` the window's running drag moves, `[x, y, width, height, rotation]` each, for the other authors.
pub fn shared_ghosts(doc: &LayoutSnapshot, page: &Page, transient: &LayoutWindowTransient) -> Vec<f64> {
    let Some(preview) = provisional_bounds(doc, transient) else { return Vec::new() };
    let Some(at) = doc.pages.iter().position(|candidate| candidate.id == page.id) else { return Vec::new() };
    (0..page.frames.len()).filter_map(|index| preview.bounds(doc, at, index)).take(crate::presence::LAYOUT_PRESENCE_GHOSTS).flat_map(|bounds| [bounds.x, bounds.y, bounds.width, bounds.height, bounds.rotation].map(|value| (value * 10.0).round() / 10.0)).collect()
}

/// 🔦️ The ids drawn as selected: while a marquee is dragged, what releasing it would select.
fn shown_selection(doc: &LayoutSnapshot, page: &Page, transient: &LayoutWindowTransient, selected: &[String]) -> Vec<String> {
    match transient.pointer.as_deref().filter(|pointer| pointer.kind == "marquee" && pointer.travelled) {
        Some(pointer) => gesture::with_cache(|cache| gesture::marquee_selection(doc, page, pointer, cache)),
        None => selected.to_vec(),
    }
}

/// 📡️ Tells the host, on the meta layer it reads first, to draw rulers and that a press is under way.
fn arm_gestures(layers: &mut [Value], window: &CanvasWindow<'_>, transient: &LayoutWindowTransient) {
    if let Some(meta) = layers.iter_mut().find(|layer| layer["role"] == "meta") {
        meta["rulers"] = Value::Bool(window.rulers);
        meta["gesture"] = Value::Bool(transient.pointer.is_some());
    }
}

/// 🖐️ The pointer gesture's chrome; resize handles belong to the Select tool alone.
fn gesture_layers(doc: &LayoutSnapshot, page: &Page, window: &CanvasWindow<'_>, transient: &LayoutWindowTransient, selected: &[String], active_tool: &str) -> Vec<Value> {
    if !(active_tool.is_empty() || active_tool == select::TOOL_ID) {
        return Vec::new();
    }
    gesture::overlay(doc, page, window.camera.zoom, transient.pointer.as_deref(), selected)
}

/// 📋️ The lines of a window notice as text fixed to the top left corner of the viewport, first line on top.
fn notice_layers(lines: &[String]) -> impl Iterator<Item = Value> + '_ {
    const SIZE: f64 = 12.0;
    lines.iter().enumerate().map(move |(index, line)| {
        let y = SIZE + SIZE * 1.5 * index as f64;
        serde_json::json!({ "id": format!("layout.notice.{index}"), "kind": "text", "viewportAnchored": true, "x": SIZE, "y": y, "width": SIZE * line.chars().count() as f64 * 0.6, "height": SIZE, "text": { "content": line, "size": SIZE, "fontFamily": "Anta" }, "fill": { "color": [0.72, 0.38, 0.0, 1.0] } })
    })
}

/// 🧵️ Supplies the addressed canvas window's state and its authoring overlays; a window with a transient is a Blueprint.
pub fn prepare_render_work(
    work: &mut semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork,
    doc: &LayoutSnapshot,
    app: &LayoutConfig,
    window: &CanvasWindow<'_>,
    transient: Option<&LayoutWindowTransient>,
    interaction: &LayoutInteractionSnapshot,
    active_tool: &str,
) -> Result<(), String> {
    use semio_s_artifact_layout_layout_engine::render_work::CanvasRenderInput;
    let camera = [window.camera.x, window.camera.y, window.camera.zoom];
    let Some(transient) = transient else {
        let overlay = serde_json::to_string(&gumball_layers(doc, app, window.page_id, interaction, active_tool, false, None)).map_err(|error| error.to_string())?;
        return work.prepare(doc, CanvasRenderInput { overlay: if overlay == "[]" { String::new() } else { overlay }, framing: crate::modes::edit::windows::zoom::window_framing(doc, window.page_id, window.framing), ..CanvasRenderInput::preview(window.page_id, camera) });
    };
    let preview = provisional_bounds(doc, transient);
    let page = page_or_first(doc, window.page_id);
    let selected = page.map_or_else(|| interaction.ids.clone(), |page| shown_selection(doc, page, transient, &interaction.ids));
    let mut overlay = Vec::new();
    let drop = &transient.drop_preview;
    if !drop.kind.is_empty() && drop.kind != "page" {
        overlay.push(chrome_layer("layout.drop-preview", &rect_segments(drop.x, drop.y, LAYOUT_DROP_PREVIEW_WIDTH, LAYOUT_DROP_PREVIEW_HEIGHT), Some(drop_preview_fill(&drop.kind)), Some(([0.1, 0.45, 0.95, 0.85], 2.0, None))));
    }
    overlay.extend(gumball_layers(doc, app, window.page_id, interaction, active_tool, true, preview.as_ref()));
    arm_gestures(&mut overlay, window, transient);
    if let Some(page) = page { overlay.extend(gesture_layers(doc, page, window, transient, &selected, active_tool)); }
    if let Some(page) = page { overlay.extend(crate::presence::peer_layers(page, window.camera.zoom, &interaction.peers, interaction.locale.unwrap_or(semio_plugin::Locale::En))); }
    overlay.extend(notice_layers(window.notice));
    let overlay = serde_json::to_string(&overlay).map_err(|error| error.to_string())?;
    work.prepare(doc, CanvasRenderInput {
        page_id: window.page_id, camera, selected_ids: &selected,
        hovered_id: interaction.hovered_id(), blueprint: true, chrome: window.chrome, preview, overlay, text_edit: transient.text_edit.clone(), framing: crate::modes::edit::windows::zoom::window_framing(doc, window.page_id, window.framing),
    })
}
