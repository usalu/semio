//! 🏷️ Labels and overlays: the label chrome, the legible font clamp, the overlay rows, the node graph labels, the overlay snapshot and the selection marquee and bounds. See [`super`].

use flow::FlowHostScreenPointer as _;
use super::*;
use semio_renderer_wgpu_engine_board::paint2d::paint2d_pixel_selection_progress;
use semio_os_node_graph::{provisional_marks, provisional_nodes, ProvisionalMark, ProvisionalShape};
use semio_os_node_graph::{catalogue_displays, display_places, display_values, DisplayContent, DisplayDeclaration};
use semio_os_node_graph::{annotation_hue, annotation_look, annotation_rows, parse_annotations, AnnotationBoxIndex, AnnotationRect, CanvasAnnotation, ANNOTATION_TINT};
use semio_ui_wgpu_widget_kit::draw_text;

//#region NodeGraph
struct LabelInteractionChrome {
    selected_ids: HashSet<String>,
    highlighted_ids: HashSet<String>,
    pub(in super::super) hovered_id: Option<String>,
    dimmed_ids: Vec<String>,
}

fn label_chrome_from_flow(host: &FlowHost) -> LabelInteractionChrome {
    let selected=host.selected_widget_ids();
    let preselect: Value = serde_json::from_str(&host.preselect_widget_ids_json()).unwrap_or(json!({}));
    let pre_ids: Vec<String> = preselect.get("ids").and_then(|v| v.as_array()).map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let removed: Vec<String> = preselect.get("removedIds").and_then(|v| v.as_array()).map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let (selected_ids, highlighted_ids) = if pre_ids.is_empty() && removed.is_empty() { (selected.into_iter().collect(), HashSet::new()) } else { (pre_ids.into_iter().collect(), removed.into_iter().collect()) };
    LabelInteractionChrome { selected_ids, highlighted_ids, hovered_id: host.hovered_widget_id(), dimmed_ids: host.preview_off_widget_ids() }
}

fn label_chrome_from_graph(host: &GraphHost) -> LabelInteractionChrome {
    let selected = host.dag.graph.selected_node_ids();
    let pre_ids = host.dag.graph.preselect_widget_ids();
    let removed = host.dag.graph.preselect_removed_widget_ids();
    let (selected_ids, highlighted_ids) = if pre_ids.is_empty() && removed.is_empty() { (selected.into_iter().collect(), HashSet::new()) } else { (pre_ids.into_iter().collect(), removed.into_iter().collect()) };
    LabelInteractionChrome { selected_ids, highlighted_ids, hovered_id: hovered_node_id(&host.dag.viewport, &host.dag.graph), dimmed_ids: Vec::new() }
}

fn label_overlay_fill(theme: &Theme, node_id: &str, ghost: bool, chrome: &LabelInteractionChrome) -> Rgba {
    if ghost {
        return theme.text_muted;
    }
    if chrome.dimmed_ids.iter().any(|id| id == node_id) {
        return theme.text_muted.with_alpha(0.5);
    }
    if chrome.selected_ids.contains(node_id) {
        return theme.active_foreground;
    }
    if chrome.highlighted_ids.contains(node_id) {
        return theme.text_muted;
    }
    if chrome.hovered_id.as_deref() == Some(node_id) {
        return theme.active_foreground;
    }
    theme.text_element
}

/// 📰️ Draws one row of the engine's label frame: the text is already chosen and measured, so it is never refitted here.
fn paint_label_overlay_row(ctx: &mut FrameworkWidgetContext<'_>, inner: Rect, cam_x: f64, cam_y: f64, zoom: f64, row: &Value, chrome: &LabelInteractionChrome) {
    let role = row.get("role").and_then(|v| v.as_str()).unwrap_or("");
    let text = row.get("text").and_then(|v| v.as_str()).unwrap_or("");
    if text.is_empty() || !matches!(role, "title" | "port" | "value" | "type" | "summary" | "error" | "control") {
        return;
    }
    let number = |key: &str| row.get(key).and_then(|v| v.as_f64()).unwrap_or(0.0);
    let font_px = number("px") as f32;
    let node_id = row.get("id").and_then(|v| v.as_str()).unwrap_or("");
    let ghost = row.get("ghost").and_then(|v| v.as_bool()).unwrap_or(false);
    let (anchor_x, anchor_y) = world_to_screen_inner(inner, cam_x, cam_y, zoom, number("x"), number("y"));
    let (text_w, text_h) = ctx.atlas.measure_text(text, font_px);
    let tx = match row.get("align").and_then(|v| v.as_str()) {
        Some("left") => anchor_x,
        Some("right") => anchor_x - text_w,
        _ => anchor_x - text_w * 0.5,
    };
    let fill = match row.get("tone").and_then(|v| v.as_str()) {
        Some("secondary") => ctx.theme.text_muted,
        _ => label_overlay_fill(ctx.theme, node_id, ghost, chrome),
    };
    let dimmed = chrome.dimmed_ids.iter().any(|id| id == node_id);
    let alpha = number("opacity") as f32 * if ghost { 0.85 } else if dimmed { 0.5 } else { 1.0 };
    draw_text_overlay(ctx, text, tx, anchor_y + text_h * 0.5, font_px, fill.with_alpha(fill.a * alpha));
}

const PROVISIONAL_DASH: f32 = 4.0;
const PROVISIONAL_GAP: f32 = 3.0;

fn paint_dashed_line(ctx: &mut FrameworkWidgetContext<'_>, from: [f32; 2], to: [f32; 2], color: Rgba) {
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    let mut start = 0.0;
    while start < length {
        let end = (start + PROVISIONAL_DASH).min(length);
        let at = |distance: f32| [from[0] + (to[0] - from[0]) * distance / length, from[1] + (to[1] - from[1]) * distance / length];
        let ([x0, y0], [x1, y1]) = (at(start), at(end));
        ctx.draw.push_line(x0, y0, x1, y1, color, 1.0);
        start += PROVISIONAL_DASH + PROVISIONAL_GAP;
    }
}

/// ✋️ Draws one provisional mark: a shape, never a colour alone, in the theme's text colour.
fn paint_provisional_mark(ctx: &mut FrameworkWidgetContext<'_>, inner: Rect, mark: &ProvisionalMark) {
    let (left, top, width, height) = (inner.x + mark.left as f32, inner.y + mark.top as f32, mark.width as f32, mark.height as f32);
    let color = ctx.theme.text_element;
    match mark.shape {
        ProvisionalShape::Frame => {
            for (from, to) in [([left, top], [left + width, top]), ([left + width, top], [left + width, top + height]), ([left + width, top + height], [left, top + height]), ([left, top + height], [left, top])] {
                paint_dashed_line(ctx, from, to, color);
            }
        }
        ProvisionalShape::Rule => paint_dashed_line(ctx, [left, top], [left + width, top], color),
        ProvisionalShape::Dot => {
            let ring = ctx.theme.canvas_clear;
            ctx.draw.push_rounded([left - 2.0, top - 2.0, width + 4.0, height + 4.0], ring, width * 0.5 + 2.0);
            ctx.draw.push_rounded([left, top, width, height], color, width * 0.5);
        }
    }
}

/// 🗒️ The comments, frames and node boxes of one surface, rebuilt only when its capabilities or its node list change.
pub(super) struct AnnotationScene {
    capabilities: String,
    nodes: (usize, usize),
    pub(super) annotations: Vec<CanvasAnnotation>,
    pub(super) index: AnnotationBoxIndex,
}

/// 🗒️ What the last paint of `surface_id` held, which is what a pointer can see.
pub(super) fn painted_annotations(surface_id: &str) -> Option<std::rc::Rc<AnnotationScene>> {
    ANNOTATION_SCENES.with(|cell| cell.borrow().get(surface_id).cloned())
}

thread_local! {
    static ANNOTATION_SCENES: std::cell::RefCell<HashMap<String, std::rc::Rc<AnnotationScene>>> = std::cell::RefCell::new(HashMap::new());
}

fn annotation_scene(scene: &UiComponentSceneNode) -> Option<std::rc::Rc<AnnotationScene>> {
    let capabilities = scene.node_graph.as_ref().and_then(|graph| graph.capabilities_json.as_deref()).filter(|json| json.contains("\"annotations\""));
    let Some(capabilities) = capabilities else {
        ANNOTATION_SCENES.with(|cell| cell.borrow_mut().remove(&scene.host_id));
        return None;
    };
    ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let dag = match map.get(&scene.host_id)?.node_graph.as_ref()? {
            NodeGraphEngine::Flow(host) => &host.dag,
            NodeGraphEngine::Dag(host) => &host.dag,
        };
        let held = &dag.graph.host_snapshot.nodes;
        let nodes = (held.as_ptr() as usize, held.len());
        ANNOTATION_SCENES.with(|scenes| {
            let mut scenes = scenes.borrow_mut();
            if let Some(known) = scenes.get(&scene.host_id).filter(|known| known.nodes == nodes && known.capabilities == capabilities) {
                return Some(known.clone());
            }
            let boxes = held.iter().map(|node| AnnotationRect { left: node.x - node.width / 2.0, top: node.y - node.height / 2.0, width: node.width, height: node.height }).collect();
            let built = std::rc::Rc::new(AnnotationScene { capabilities: capabilities.to_string(), nodes, annotations: parse_annotations(Some(capabilities)), index: AnnotationBoxIndex::new(boxes) });
            scenes.insert(scene.host_id.clone(), built.clone());
            Some(built)
        })
    })
}

/// 🗒️ Draws the comments and frames in view: a tinted, bordered area and its text where it covers no node.
fn paint_annotations(ctx: &mut FrameworkWidgetContext<'_>, inner: Rect, camera: (f64, f64, f64), surface_id: &str, held: &AnnotationScene) {
    let size = (f64::from(inner.w), f64::from(inner.h));
    let view = AnnotationRect { left: 0.0, top: 0.0, width: size.0, height: size.1 };
    let preview = annotation_preview(surface_id);
    let focused = focused_annotation(surface_id);
    for annotation in &held.annotations {
        let annotation = preview.as_ref().map_or(std::borrow::Cow::Borrowed(annotation), |preview| preview.applied(annotation));
        let look = annotation_look(&annotation, camera, size, &held.index);
        if !look.rect.overlaps(&view) {
            continue;
        }
        let left = (look.rect.left.max(-1.0)) as f32;
        let top = (look.rect.top.max(-1.0)) as f32;
        let right = ((look.rect.left + look.rect.width).min(size.0 + 1.0)) as f32;
        let bottom = ((look.rect.top + look.rect.height).min(size.1 + 1.0)) as f32;
        let [r, g, b] = annotation_hue(&annotation.color);
        let hue = Rgba::from_srgb8(r, g, b, 255);
        let (x0, y0, x1, y1) = (inner.x + left, inner.y + top, inner.x + right, inner.y + bottom);
        ctx.draw.push_rounded([x0, y0, x1 - x0, y1 - y0], hue.with_alpha(ANNOTATION_TINT), ctx.theme.border_radius);
        for (from, to) in [([x0, y0], [x1, y0]), ([x1, y0], [x1, y1]), ([x1, y1], [x0, y1]), ([x0, y1], [x0, y0])] {
            ctx.draw.push_line(from[0], from[1], to[0], to[1], hue, if focused.as_deref() == Some(annotation.id.as_str()) { 3.0 } else { 1.0 });
        }
        let Some((area, shown)) = look.text else {
            continue;
        };
        let px = look.px as f32;
        let height = area.height / look.lines.max(1) as f64;
        let color = ctx.theme.text_element;
        let rows = annotation_rows(&shown, area.width, look.lines, |text| f64::from(ctx.atlas.measure_text(text, px).0));
        for (at, row) in rows.iter().enumerate() {
            let (_, glyph) = ctx.atlas.measure_text(row, px);
            let baseline = inner.y + (area.top + at as f64 * height + height * 0.5) as f32 + glyph * 0.5;
            draw_text_overlay(ctx, row, inner.x + area.left as f32, baseline, px, color);
        }
    }
}

/// 📺️ The displayed values and node boxes of one surface, rebuilt only when its evaluation, catalogue or node list change.
struct DisplayScene {
    key: (String, u64, (usize, usize)),
    boxes: Vec<AnnotationRect>,
    contents: Vec<DisplayContent>,
    index: AnnotationBoxIndex,
}

thread_local! {
    static DISPLAY_DECLARATIONS: std::cell::RefCell<HashMap<String, (u64, std::rc::Rc<Vec<DisplayDeclaration>>)>> = std::cell::RefCell::new(HashMap::new());
    static DISPLAY_SCENES: std::cell::RefCell<HashMap<String, std::rc::Rc<DisplayScene>>> = std::cell::RefCell::new(HashMap::new());
}

/// 📚️ Keeps the displays the catalogue just installed on `surface_id` declares.
pub(super) fn note_display_catalogue(surface_id: &str, catalogue_json: &str) {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(catalogue_json, &mut hasher);
    let stamp = std::hash::Hasher::finish(&hasher);
    DISPLAY_DECLARATIONS.with(|cell| {
        let mut held = cell.borrow_mut();
        if held.get(surface_id).is_none_or(|(known, _)| *known != stamp) {
            held.insert(surface_id.to_string(), (stamp, std::rc::Rc::new(catalogue_displays(catalogue_json))));
        }
    });
}

fn display_scene(scene: &UiComponentSceneNode) -> Option<std::rc::Rc<DisplayScene>> {
    let graph = scene.node_graph.as_ref()?;
    let eval = graph.eval_json.as_deref()?;
    let (stamp, declarations) = DISPLAY_DECLARATIONS.with(|cell| cell.borrow().get(&scene.host_id).cloned()).filter(|(_, declarations)| !declarations.is_empty())?;
    ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let dag = match map.get(&scene.host_id)?.node_graph.as_ref()? {
            NodeGraphEngine::Flow(host) => &host.dag,
            NodeGraphEngine::Dag(host) => &host.dag,
        };
        let nodes = &dag.graph.host_snapshot.nodes;
        let at = (nodes.as_ptr() as usize, nodes.len());
        DISPLAY_SCENES.with(|scenes| {
            let mut scenes = scenes.borrow_mut();
            if let Some(known) = scenes.get(&scene.host_id).filter(|known| known.key.1 == stamp && known.key.2 == at && known.key.0 == eval) {
                return Some(known.clone());
            }
            let snapshot: Value = graph.host_snapshot_json.as_deref().and_then(|json| serde_json::from_str(json).ok()).unwrap_or(Value::Null);
            let operators: Vec<(String, String)> = snapshot["widgets"].as_array().into_iter().flatten().filter_map(|widget| Some((widget["id"].as_str()?.to_string(), widget["neuronKind"].as_str().unwrap_or_default().to_string()))).collect();
            let held = node_boxes(dag);
            let by_id: HashMap<&str, AnnotationRect> = held.iter().map(|(id, rect)| (id.as_str(), *rect)).collect();
            let (boxes, contents) = display_values(&declarations, &operators, eval).into_iter().filter_map(|(id, content)| by_id.get(id.as_str()).map(|rect| (*rect, content))).unzip();
            let index = AnnotationBoxIndex::new(held.iter().map(|(_, rect)| *rect).collect());
            let built = std::rc::Rc::new(DisplayScene { key: (eval.to_string(), stamp, at), boxes, contents, index });
            scenes.insert(scene.host_id.clone(), built.clone());
            Some(built)
        })
    })
}

fn display_rows(content: &DisplayContent) -> Vec<String> {
    let more = |shown: usize, total: usize| (total > shown).then(|| format!("+{}", total - shown));
    match content {
        DisplayContent::Text(text) => vec![text.clone()],
        DisplayContent::Color(color) => vec![color.clone()],
        DisplayContent::Image(_) => vec!["SVG / PNG".to_string()],
        DisplayContent::Table { keyed, rows, total } => rows.iter().map(|(key, cells)| if *keyed { format!("{key}: {}", cells.join("  ")) } else { cells.join("  ") }).chain(more(rows.len(), *total)).collect(),
        DisplayContent::Chart { total, low, high, .. } => vec![format!("{low} – {high} ({total})")],
        DisplayContent::Tree { lines, total } => lines.iter().map(|(depth, text)| format!("{}{text}", "  ".repeat(*depth))).chain(more(lines.iter().filter(|line| line.0 == 0).count(), *total)).collect(),
    }
}

/// 📺️ Draws the declared value displays under the visible nodes.
fn paint_displays(ctx: &mut FrameworkWidgetContext<'_>, inner: Rect, camera: (f64, f64, f64), scene: &UiComponentSceneNode) {
    let Some(held) = display_scene(scene) else { return };
    let size = (f64::from(inner.w), f64::from(inner.h));
    let px = 11.0_f32;
    for place in display_places(&held.boxes, &held.index, camera, size) {
        let content = &held.contents[place.index];
        let (x, y) = (inner.x + place.rect.left as f32, inner.y + place.rect.top as f32);
        let (width, height) = (place.rect.width as f32, place.rect.height as f32);
        let background = ctx.theme.canvas_clear;
        ctx.draw.push_rounded([x, y, width, height], background, ctx.theme.border_radius);
        let color = ctx.theme.text_element;
        for (from, to) in [([x, y], [x + width, y]), ([x + width, y], [x + width, y + height]), ([x + width, y + height], [x, y + height]), ([x, y + height], [x, y])] {
            ctx.draw.push_line(from[0], from[1], to[0], to[1], color, 1.0);
        }
        let rows = display_rows(content);
        let shown = if place.panel { ((height - 8.0) / (px * 1.35)) as usize } else { 1 };
        for (at, row) in rows.iter().take(shown).enumerate() {
            let fitted = annotation_rows(row, f64::from(width - 8.0), 1, |text| f64::from(ctx.atlas.measure_text(text, px).0));
            draw_text_overlay(ctx, fitted.first().map_or("", String::as_str), x + 4.0, y + 4.0 + px * (1.35 * at as f32 + 1.0), px, color);
        }
        match content {
            DisplayContent::Color(hex) if hex.len() == 7 => {
                let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or_default();
                ctx.draw.push_rounded([x + width - 16.0, y + 4.0, 12.0, 12.0], Rgba::from_srgb8(channel(1), channel(3), channel(5), 255), 2.0);
            }
            DisplayContent::Chart { points, low, high, .. } if place.panel && points.len() > 1 => {
                let (top, bottom) = (y + 24.0, y + height - 6.0);
                let span = if high > low { high - low } else { 1.0 };
                let point = |at: usize| [x + 6.0 + (width - 12.0) * at as f32 / (points.len() - 1) as f32, bottom - (bottom - top) * ((points[at] - low) / span) as f32];
                for at in 1..points.len() {
                    let (from, to) = (point(at - 1), point(at));
                    ctx.draw.push_line(from[0], from[1], to[0], to[1], color, 1.5);
                }
            }
            _ => {}
        }
    }
}

pub fn paint_node_graph_labels(ctx: &mut FrameworkWidgetContext<'_>, scene: &UiComponentSceneNode, inner: Rect) {
    let provisional = provisional_nodes(scene.node_graph.as_ref().and_then(|graph| graph.capabilities_json.as_deref()));
    let snapshot = ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let entry = map.get(&scene.host_id)?;
        let (state_json, chrome, dag) = match entry.node_graph.as_ref()? {
            NodeGraphEngine::Flow(host) => (host.label_overlay_paint_state_json().ok()?, label_chrome_from_flow(host), &host.dag),
            NodeGraphEngine::Dag(host) => (host.label_overlay_paint_state_json().ok()?, label_chrome_from_graph(host), &host.dag),
        };
        let positions: HashMap<String, (f64, f64)> = dag.graph.host_snapshot.nodes.iter().filter(|node| provisional.contains(&node.id)).map(|node| (node.id.clone(), (node.x, node.y))).collect();
        Some((state_json, chrome, positions))
    });
    let Some((state_json, chrome, positions)) = snapshot else {
        return;
    };
    let Ok(state) = serde_json::from_str::<Value>(&state_json) else {
        return;
    };
    let cam = state.get("camera").cloned().unwrap_or(json!({}));
    let cam_x = cam.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let cam_y = cam.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let zoom = cam.get("zoom").and_then(|v| v.as_f64()).unwrap_or(1.0);
    let labels = state.get("labels").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    if let Some(held) = annotation_scene(scene) {
        paint_annotations(ctx, inner, (cam_x, cam_y, zoom), &scene.host_id, &held);
    }
    for row in &labels {
        paint_label_overlay_row(ctx, inner, cam_x, cam_y, zoom, row, &chrome);
    }
    paint_displays(ctx, inner, (cam_x, cam_y, zoom), scene);
    if let Some(preview) = annotation_preview(&scene.host_id) {
        for ghost in preview.ghost_nodes() {
            let [x0, y0] = [((ghost.left - cam_x) * zoom + f64::from(inner.w) / 2.0) as f32 + inner.x, ((ghost.top - cam_y) * zoom + f64::from(inner.h) / 2.0) as f32 + inner.y];
            let [x1, y1] = [x0 + (ghost.width * zoom) as f32, y0 + (ghost.height * zoom) as f32];
            let color = ctx.theme.text_element;
            for (from, to) in [([x0, y0], [x1, y0]), ([x1, y0], [x1, y1]), ([x1, y1], [x0, y1]), ([x0, y1], [x0, y0])] {
                paint_dashed_line(ctx, from, to, color);
            }
        }
    }
    for mark in &provisional_marks(&provisional, &labels, (cam_x, cam_y, zoom), (f64::from(inner.w), f64::from(inner.h)), |id| positions.get(id).copied()) {
        paint_provisional_mark(ctx, inner, mark);
    }
}

struct NodeGraphOverlaySnapshot {
    preview_points_json: String,
    preview_crossing: bool,
    preview_method: String,
    selection_bounds_json: String,
}

fn node_graph_overlay_snapshot(surface_id: &str) -> Option<NodeGraphOverlaySnapshot> {
    ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let entry = map.get(surface_id)?;
        match entry.node_graph.as_ref() {
            Some(NodeGraphEngine::Flow(host)) => Some(NodeGraphOverlaySnapshot {
                preview_points_json: host.selection_preview_points_json(),
                preview_crossing: host.selection_preview_crossing(),
                preview_method: host.selection_preview_method().to_string(),
                selection_bounds_json: host.selection_union_bounds_screen_json(),
            }),
            Some(NodeGraphEngine::Dag(host)) => Some(NodeGraphOverlaySnapshot {
                preview_points_json: host.dag.graph.selection_preview_points_json(),
                preview_crossing: host.dag.graph.selection_preview_crossing(),
                preview_method: host.dag.graph.selection_preview_method().to_string(),
                selection_bounds_json: selection_union_bounds_screen_json(&host.dag.viewport, &host.dag.graph),
            }),
            None => None,
        }
    })
}

fn parse_selection_preview_points(json: &str) -> Vec<(f32, f32)> {
    serde_json::from_str::<Vec<[f64; 2]>>(json).unwrap_or_default().into_iter().map(|point| (point[0] as f32, point[1] as f32)).collect()
}

fn paint_node_graph_selection_marquee(ctx: &mut FrameworkWidgetContext<'_>, inner: Rect, points: &[(f32, f32)], crossing: bool, method: &str, theme: &Theme) {
    if points.len() < 2 {
        return;
    }
    let lasso = method == "lasso";
    let global: Vec<[f32; 2]> = points.iter().map(|(x, y)| [inner.x + x, inner.y + y]).collect();
    semio_ui_draw_contract::paint_selection_marquee(&mut ctx.draw, theme, crossing, lasso, &global, true);
}

/// 🖌️🧭️ Paints the canvas overlays with the same placement React uses for a live marquee
/// (`SelectionMarquee`, `🖌️Paint2dHost/🟦️.tsx:178`) and the navigator's "you are here" viewport
/// rectangle (`overlayRect`, `:275`). Both are chrome — neither belongs in the vello raster the
/// composite phase pushes. The progress indicator belongs to the same overlay phase.
pub fn paint_paint2d_overlays(ctx: &mut FrameworkWidgetContext<'_>, scene: &UiComponentSceneNode, inner: Rect) -> bool {
    let Some(paint) = scene.paint_2d.as_ref() else {
        return true;
    };
    let theme = *ctx.theme;
    if let Some(rect) = paint2d_navigator_overlay_rect(scene) {
        let bounds = [inner.x + rect[0], inner.y + rect[1], rect[2], rect[3]];
        ctx.draw.push_solid(bounds, theme.accent.with_alpha(0.12));
        ctx.draw.push_line(bounds[0], bounds[1], bounds[0] + bounds[2], bounds[1], theme.accent, theme.stroke_hairline);
        ctx.draw.push_line(bounds[0], bounds[1] + bounds[3], bounds[0] + bounds[2], bounds[1] + bounds[3], theme.accent, theme.stroke_hairline);
        ctx.draw.push_line(bounds[0], bounds[1], bounds[0], bounds[1] + bounds[3], theme.accent, theme.stroke_hairline);
        ctx.draw.push_line(bounds[0] + bounds[2], bounds[1], bounds[0] + bounds[2], bounds[1] + bounds[3], theme.accent, theme.stroke_hairline);
    } else if let Some((points, crossing, lasso)) = paint2d_marquee_overlay(&scene.host_id, &paint.active_utility) {
        semio_ui_draw_contract::paint_selection_marquee(ctx.draw, &theme, crossing, lasso, &points, true);
    }
    if let Some((completed, total)) = paint2d_pixel_selection_progress(&scene.host_id) {
        if ctx.draw.try_reserve_retained_items(128).is_err() {
            return false;
        }
        let width = (inner.w - 24.0).clamp(0.0, 220.0);
        let x = inner.x + 12.0;
        let y = inner.y + 12.0;
        let fraction = if total == 0 { 0.0 } else { completed as f32 / total as f32 };
        let panel = [x, y, width, 32.0];
        ctx.draw.push_rounded(panel, theme.panel, theme.border_radius);
        ctx.draw.push_loading_border(panel, theme.accent, theme.border_radius, theme.stroke_hairline);
        ctx.draw.push_solid([x + 4.0, y + 27.0, (width - 8.0).max(0.0) * fraction, 2.0], theme.accent);
        draw_text(ctx, &format!("{:.0}% · ⎋", fraction * 100.0), x + 8.0, y + 21.0, theme.font_size_small, theme.text);
    }
    true
}

fn paint_node_graph_selection_bounds(ctx: &mut FrameworkWidgetContext<'_>, inner: Rect, bounds_json: &str, theme: &Theme) {
    if bounds_json.trim() == "null" {
        return;
    }
    let Ok(value) = serde_json::from_str::<Value>(bounds_json) else {
        return;
    };
    let x = value.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let y = value.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let w = value.get("width").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let h = value.get("height").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let rx = inner.x + x;
    let ry = inner.y + y;
    let stroke = theme.text_element.with_alpha(0.95);
    ctx.draw.push_line_overlay(rx, ry, rx + w, ry, stroke, 1.0);
    ctx.draw.push_line_overlay(rx + w, ry, rx + w, ry + h, stroke, 1.0);
    ctx.draw.push_line_overlay(rx + w, ry + h, rx, ry + h, stroke, 1.0);
    ctx.draw.push_line_overlay(rx, ry + h, rx, ry, stroke, 1.0);
}

pub fn paint_node_graph_overlays(ctx: &mut FrameworkWidgetContext<'_>, scene: &UiComponentSceneNode, inner: Rect) {
    let Some(snapshot) = node_graph_overlay_snapshot(&scene.host_id) else {
        return;
    };
    let points = parse_selection_preview_points(&snapshot.preview_points_json);
    paint_node_graph_selection_marquee(ctx, inner, &points, snapshot.preview_crossing, &snapshot.preview_method, ctx.theme);
    paint_node_graph_selection_bounds(ctx, inner, &snapshot.selection_bounds_json, ctx.theme);
}
//#endregion NodeGraph
