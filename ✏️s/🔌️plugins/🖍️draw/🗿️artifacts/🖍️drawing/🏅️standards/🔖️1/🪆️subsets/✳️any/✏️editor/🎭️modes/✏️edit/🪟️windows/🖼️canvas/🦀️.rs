//! 🖼️ Drawing play app — the canvas window's render() (constitutional: was `ui`'s `Render` region).

use semio_s_artifact_draw_drawing_geometry::generators::{constrain_drag, generator_segments};
use semio_s_artifact_draw_drawing_geometry::brush::BrushStroke;
use crate::{draft_preview_segments, pen_anchors, DrawingPenHintKind, shape_preview_segments, sketch_preview_segments, DrawingGesturePreview, DrawingGesturePreviewPhase, DrawingPeerGesture};
use semio_s_artifact_draw_drawing_geometry::handles::gradient::{gradient_handles, DrawingPaintSlot};
use semio_s_artifact_draw_drawing_model::{DrawingArtboard, PathSegment};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_framework_value::DslValue;
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY};
pub use crate::outline;
use semio_plugin::{scene_surface, BuiltNode, Canvas2dScene, UiAssemblyResult};

pub use crate::DRAWING_PLAY_WINDOW_CANVAS;
pub const DRAWING_PLAY_SURFACE_ID: &str = "drawing.play.composite";
pub const DRAWING_PLAY_BODY_COMPOSITE: &str = "drawing.play.composite";

pub use crate::config;
pub use crate::guide_options;
pub use crate::snapping_options;
pub use crate::shape_options;
pub use crate::transient;
pub use crate::window_picture;

#[path = "♻️window-cache/🦀️.rs"]
mod window_cache;
pub use window_cache::{close_picture_cache, maintain_picture_cache, mark_picture_window, picture_cache_close_demand, picture_cache_is_empty, picture_cache_maintenance_demand, picture_cache_maintenance_pending};

/// 🚚️ Above this many moved ids a drag publishes one shared transform instead of the moved records.
pub const DRAWING_SHARED_MOVE_LIMIT: usize = 16;

const DRAWING_OVERLAY_SELECTION_STROKE: [f64; 4] = [0.98, 0.75, 0.14, 0.95];
const DRAWING_OVERLAY_SELECTION_FILL: [f64; 4] = [0.98, 0.75, 0.14, 0.16];
const DRAWING_OVERLAY_MARQUEE_STROKE: [f64; 4] = [0.36, 0.65, 0.98, 0.9];
const DRAWING_OVERLAY_MARQUEE_FILL: [f64; 4] = [0.36, 0.65, 0.98, 0.12];
const DRAWING_ARTBOARD_FILL: [f64; 4] = [0.969, 0.953, 0.890, 1.0];
const DRAWING_ARTBOARD_STROKE: [f64; 4] = [0.198, 0.223, 0.205, 0.55];
const DRAWING_ARTBOARD_LABEL: [f64; 4] = [0.198, 0.223, 0.205, 0.92];
const DRAWING_OVERLAY_GUIDE_STROKE: [f64; 4] = [0.86, 0.15, 0.47, 0.95];
const DRAWING_OVERLAY_VEIL_FILL: [f64; 4] = [0.5, 0.5, 0.5, 0.35];
const DRAWING_VEIL_EXTENT: f64 = 1.0e6;

fn overlay_record<T: semio_framework_value::ToValue + ?Sized>(id: &str, transform: [f64; 6], segments: &T, fill: Option<[f64; 4]>, stroke_color: [f64; 4], stroke_width: f64) -> DslValue {
    let is_artboard = id == "artboard:frame";
    DslValue::object([
        ("id".to_string(), DslValue::String(id.to_string())),
        ("role".to_string(), DslValue::String("overlay".to_string())),
        ("framing".to_string(), DslValue::Bool(is_artboard)),
        ("chrome".to_string(), DslValue::Bool(!id.starts_with("artboard:"))),
        ("transform".to_string(), semio_framework_value::ToValue::to_value(&transform.to_vec())),
        ("segments".to_string(), semio_framework_value::ToValue::to_value(segments)),
        ("fill".to_string(), fill.map_or(DslValue::Null, |color| DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&color.to_vec()))]))),
        (
            "stroke".to_string(),
            DslValue::object([
                ("color".to_string(), semio_framework_value::ToValue::to_value(&stroke_color.to_vec())),
                ("width".to_string(), DslValue::float(stroke_width)),
                ("cap".to_string(), DslValue::String("round".to_string())),
                ("join".to_string(), DslValue::String("round".to_string())),
            ]),
        ),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("blendMode".to_string(), DslValue::String("normal".to_string())),
        ("visible".to_string(), DslValue::Bool(true)),
        ("fillRule".to_string(), DslValue::String("evenodd".to_string())),
    ])
}

/// 🖋️ The glyph outlines of the text being typed, painted as the committed text paints.
fn draft_text_record(transform: [f64; 6], segments: &[PathSegment], color: [f64; 4]) -> DslValue {
    DslValue::object([
        ("id".to_string(), DslValue::String("overlay:text-draft".to_string())),
        ("role".to_string(), DslValue::String("overlay".to_string())),
        ("transform".to_string(), semio_framework_value::ToValue::to_value(&transform.to_vec())),
        ("segments".to_string(), semio_framework_value::ToValue::to_value(segments)),
        ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&color.to_vec()))])),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("blendMode".to_string(), DslValue::String("normal".to_string())),
        ("visible".to_string(), DslValue::Bool(true)),
        ("fillRule".to_string(), DslValue::String("nonzero".to_string())),
    ])
}

/// ✍️ Puts the glyphs being typed into the edited text's own nodes, so paint order, groups, opacity, blend mode, fill and stroke
/// are those of the committed text; `false` when the layer paints no node here.
fn draft_nodes<'a>(nodes: &mut Vec<semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'a>>, document: &'a DrawingSnapshot, layer_id: &str, draft: &[PathSegment]) -> UiAssemblyResult<bool> {
    let Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Text(text)) = semio_s_artifact_draw_drawing_model::find_drawing_layer(document, layer_id) else { return Ok(false) };
    let Some(at) = nodes.iter().position(|node| node.id == layer_id) else { return Ok(false) };
    let segments = semio_s_artifact_draw_drawing_geometry::transform_path_by_matrix(draft, [1.0, 0.0, 0.0, 1.0, text.x, text.y]);
    let outlined = nodes.get(at + 1).is_some_and(|node| node.id == layer_id);
    if let Some(stroke) = text.base.attributes.stroke.as_ref().filter(|_| outlined) {
        let mut steps = semio_s_artifact_draw_drawing_scene::decoration::DECORATION_PREVIEW_STEPS;
        let (centred, overlay) = semio_s_artifact_draw_drawing_scene::decoration::preview_decoration(&segments, nodes[at].transform, &semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero, stroke, &mut steps)
            .map_err(|error| semio_plugin::PluginAssemblyError::new("drawing.geometry.decoration", error.to_string()))?;
        nodes[at].stroke = centred.then_some(stroke);
        if overlay.is_empty() { nodes.remove(at + 1); } else { nodes[at + 1].segments = std::borrow::Cow::Owned(overlay); }
    }
    nodes[at].segments = std::borrow::Cow::Owned(segments);
    Ok(true)
}

/// 🌈️ The gradient axis, its two ends and one swatch per stop over the single selected, unlocked and visible layer.
fn gradient_overlay_records(document: &DrawingSnapshot, nodes: &[semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'_>], selection: &[String], options: &[String], preview: &DrawingGesturePreview, zoom: f64) -> Vec<DslValue> {
    let [layer_id] = selection else { return Vec::new() };
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, layer_id) { return Vec::new(); }
    let Some(node) = nodes.iter().find(|node| node.id == layer_id.as_str() && node.visible) else { return Vec::new() };
    let paint = match preview.gradient.as_ref() {
        Some((target, _, paint)) if target == layer_id => Some(paint),
        _ => semio_s_artifact_draw_drawing_model::find_drawing_layer(document, layer_id)
            .and_then(|layer| DrawingPaintSlot::from_options(options).paint(&semio_s_artifact_draw_drawing_model::layer_base(layer).attributes)),
    };
    let Some(paint) = paint else { return Vec::new() };
    let Some(handles) = gradient_handles(paint, node.transform, crate::DRAWING_PICK_TOLERANCE_PX / zoom) else { return Vec::new() };
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let square = |[x, y]: [f64; 2], radius: f64| vec![PathSegment::Move { to: [x - radius, y - radius] }, PathSegment::Line { to: [x + radius, y - radius] }, PathSegment::Line { to: [x + radius, y + radius] }, PathSegment::Line { to: [x - radius, y + radius] }, PathSegment::Close];
    let axis = vec![PathSegment::Move { to: handles.start }, PathSegment::Line { to: handles.end }];
    let mut records = vec![overlay_record("overlay:gradient-axis", identity, &axis, None, DRAWING_OVERLAY_MARQUEE_STROKE, 1.0 / zoom)];
    for (name, point) in [("start", handles.start), ("end", handles.end)] {
        records.push(overlay_record(&format!("overlay:gradient-{name}"), identity, &square(point, 5.0 / zoom), Some([1.0; 4]), DRAWING_OVERLAY_MARQUEE_STROKE, 1.5 / zoom));
    }
    for (index, (point, stop)) in handles.stops.iter().zip(semio_s_artifact_draw_drawing_model::fill::stops(paint).iter()).enumerate() {
        records.push(overlay_record(&format!("overlay:gradient-stop:{index}"), identity, &square(*point, 4.0 / zoom), Some(stop.color), DRAWING_OVERLAY_MARQUEE_STROKE, 1.0 / zoom));
    }
    records
}

/// 🎨️ Repaints the authored node and any separate filled stroke outline without changing its geometry.
fn apply_gradient_preview<'a>(
    nodes: &mut [semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'a>],
    id: &str,
    slot: DrawingPaintSlot,
    paint: &'a semio_s_artifact_draw_drawing_model::FillStyle,
    stroke: Option<&'a semio_s_artifact_draw_drawing_model::StrokeStyle>,
) {
    let Some(index) = nodes.iter().position(|node| node.id == id) else { return };
    let (main, outlines) = nodes[index..].split_first_mut().unwrap();
    match slot {
        DrawingPaintSlot::Fill => {
            if main.fill.is_some() { main.fill = Some(paint); }
        }
        DrawingPaintSlot::Stroke => {
            let Some(stroke) = stroke else { return };
            if main.stroke.is_some() { main.stroke = Some(stroke); }
            for outline in outlines.iter_mut().take_while(|node| node.id == id) {
                if outline.fill.is_some() { outline.fill = Some(paint); }
            }
        }
    }
}

/// 🧵️ The sampled path and the start-offset handle of the single selected text on a path, following an in-flight drag.
fn text_path_overlay_records(document: &DrawingSnapshot, preview: &DrawingGesturePreview, selection: &[String], zoom: f64) -> Vec<DslValue> {
    let [layer_id] = selection else { return Vec::new() };
    let grabbed = match &preview.context.grab { Some(crate::DrawingGrab::TextPath { layer_id: grabbed, baseline }) if grabbed == layer_id => Some(baseline), _ => None };
    let Some(baseline) = grabbed.cloned().or_else(|| semio_s_artifact_draw_drawing_geometry::handles::text_path::TextPathBaseline::of(document, layer_id)) else { return Vec::new() };
    let path = preview.text_path.as_ref().filter(|(id, _)| id == layer_id).map_or_else(|| baseline.path.clone(), |(_, path)| path.clone());
    let Some([x, y]) = baseline.handle(&path) else { return Vec::new() };
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let radius = 6.0 / zoom;
    let diamond = vec![PathSegment::Move { to: [x, y - radius] }, PathSegment::Line { to: [x + radius, y] }, PathSegment::Line { to: [x, y + radius] }, PathSegment::Line { to: [x - radius, y] }, PathSegment::Close];
    vec![
        overlay_record("overlay:text-path-baseline", identity, &baseline.outline(), None, DRAWING_OVERLAY_MARQUEE_STROKE, 1.0 / zoom),
        overlay_record("overlay:text-path-offset", identity, &diamond, Some([1.0; 4]), DRAWING_OVERLAY_MARQUEE_STROKE, 1.5 / zoom),
    ]
}

/// 🗂️ Above this many selected layers the canvas draws their one bounding box and no per-layer handles.
pub const DRAWING_OVERLAY_NODE_LIMIT: usize = 256;

/// 🔁️ The records of the layers the gesture preview draws differently from the document picture, each marked to take its
/// place, so a drag publishes only what moves.
/// 🎨️ The presence hue of roster colour `index` as the canvas paints it, the palette every surface shares.
fn peer_color(index: u8) -> [f64; 4] {
    const HUES: [f64; 12] = [0.0, 210.0, 120.0, 30.0, 270.0, 180.0, 330.0, 60.0, 240.0, 150.0, 300.0, 90.0];
    let hue = HUES[usize::from(index) % HUES.len()] / 30.0;
    let channel = |offset: f64| {
        let k = (offset + hue) % 12.0;
        0.45 - 0.68 * 0.45 * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    [channel(0.0), channel(8.0), channel(4.0), 1.0]
}

/// 🏷️ An author's name above their selection, the same size on screen at every zoom.
fn peer_name_record(index: usize, name: &str, [x, y]: [f64; 2], color: [f64; 4], zoom: f64) -> DslValue {
    let size = 12.0 / zoom;
    DslValue::object([
        ("id".to_string(), DslValue::String(format!("overlay:peer-name:{index}"))),
        ("role".to_string(), DslValue::String("overlay".to_string())),
        ("x".to_string(), DslValue::float(x)),
        ("y".to_string(), DslValue::float(y - size * 1.5)),
        ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&color.to_vec()))])),
        ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(name.chars().take(32).collect())), ("size".to_string(), DslValue::float(size)), ("fontFamily".to_string(), DslValue::String("Anta".to_string()))])),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("visible".to_string(), DslValue::Bool(true)),
    ])
}

/// 👥️ Every other author's selection box, moved with the drag in flight, and gesture outline in their colour.
fn peer_records(prepared: Option<&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>, peers: &[DrawingPeerGesture], zoom: f64) -> UiAssemblyResult<Vec<DslValue>> {
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut records = Vec::new();
    for (index, peer) in peers.iter().enumerate() {
        let color = peer_color(peer.color);
        if let Some(scene) = prepared.filter(|_| !peer.selected.is_empty()) {
            let bounds = semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_bounds(scene, &peer.selected).map_err(|error| semio_plugin::PluginAssemblyError::new("drawing.geometry.selection", error.to_string()))?;
            if let Some([x, y, r, b]) = bounds {
                let frame = [PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [r, y] }, PathSegment::Line { to: [r, b] }, PathSegment::Line { to: [x, b] }, PathSegment::Close];
                records.push(overlay_record(&format!("overlay:peer-selection:{index}"), peer.transform.unwrap_or(identity), &frame, None, color, 1.5 / zoom));
                records.push(peer_name_record(index, &peer.name, crate::placed_point(peer.transform.unwrap_or(identity), [x, y]), color, zoom));
            }
        }
        let points: Vec<[f64; 2]> = peer.outline.chunks_exact(2).take(crate::DRAWING_PRESENCE_POINTS).map(|pair| [pair[0], pair[1]]).collect();
        if points.len() > 1 {
            let segments: Vec<PathSegment> = points.iter().enumerate().map(|(at, &to)| if at == 0 || peer.breaks.contains(&(at as f64)) { PathSegment::Move { to } } else { PathSegment::Line { to } }).collect();
            records.push(overlay_record(&format!("overlay:peer-gesture:{index}"), identity, &segments, None, color, 1.5 / zoom));
        }
    }
    Ok(records)
}

fn replacement_records(base: &[semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'_>], shown: &[semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'_>]) -> Vec<DslValue> {
    let mut groups = std::collections::BTreeMap::<&str, Vec<&semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'_>>>::new();
    for node in base { groups.entry(node.id).or_default().push(node); }
    let mut moved = std::collections::BTreeSet::new();
    let mut at = std::collections::BTreeMap::<&str, usize>::new();
    for node in shown {
        let index = at.entry(node.id).or_default();
        let same = groups.get(node.id).and_then(|group| group.get(*index)).is_some_and(|old| old.transform == node.transform && (std::ptr::eq(old.segments.as_ref(), node.segments.as_ref()) || old.segments == node.segments) && old.groups == node.groups && old.opacity == node.opacity && old.blend_mode == node.blend_mode && old.fill == node.fill && old.stroke == node.stroke && old.crop == node.crop && old.image.map(|(_, width, height)| (width, height)) == node.image.map(|(_, width, height)| (width, height)));
        *index += 1;
        if !same { moved.insert(node.id); }
    }
    for (id, group) in &groups { if at.get(id) != Some(&group.len()) { moved.insert(*id); } }
    shown.iter().filter(|node| moved.contains(node.id)).map(|node| {
        let mut record = semio_s_artifact_draw_drawing_scene::view::canvas_record(node);
        if let DslValue::Object(fields) = &mut record {
            fields.push(("replaces".to_string(), DslValue::Bool(true)));
        }
        record
    }).collect()
}

/// ✂️ The whole picture dimmed behind the frame being cropped, the frame and its eight handles.
fn crop_overlay_records(crop: &crate::DrawingCropPreview, asset: &semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset, zoom: f64, hint: &str) -> Vec<DslValue> {
    let [x, y, width, height] = crop.source;
    let source = semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode { id: "overlay:crop-source", groups: &[], transform: semio_s_artifact_draw_drawing_geometry::multiply(crop.transform, [1.0, 0.0, 0.0, 1.0, x, y]), segments: std::borrow::Cow::Borrowed(&[]), fill: None, stroke: None, opacity: 0.35, blend_mode: "normal", visible: true, fill_rule: None, image: Some((asset, width, height)), crop: None };
    let points = crop_handles(crop, zoom);
    let below = points.iter().take(8).fold([f64::MAX, f64::MIN], |[left, bottom], &[x, y]| [left.min(x), bottom.max(y)]);
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let outline = [PathSegment::Move { to: points[0] }, PathSegment::Line { to: points[2] }, PathSegment::Line { to: points[4] }, PathSegment::Line { to: points[6] }, PathSegment::Close];
    let radius = 4.0 / zoom;
    let handles = points.iter().take(8).flat_map(|&[x, y]| [PathSegment::Move { to: [x - radius, y - radius] }, PathSegment::Line { to: [x + radius, y - radius] }, PathSegment::Line { to: [x + radius, y + radius] }, PathSegment::Line { to: [x - radius, y + radius] }, PathSegment::Close]).collect::<Vec<_>>();
    vec![
        semio_s_artifact_draw_drawing_scene::view::canvas_record(&source),
        overlay_record("overlay:crop-frame", identity, &outline[..], None, DRAWING_OVERLAY_SELECTION_STROKE, 1.0 / zoom),
        overlay_record("overlay:crop-handles", identity, &handles, Some([1.0; 4]), DRAWING_OVERLAY_SELECTION_STROKE, 1.0 / zoom),
        DslValue::object([
            ("id".to_string(), DslValue::String("overlay:crop-hint".to_string())),
            ("role".to_string(), DslValue::String("overlay".to_string())),
        ("chrome".to_string(), DslValue::Bool(true)),
            ("transform".to_string(), semio_framework_value::ToValue::to_value(&vec![1.0, 0.0, 0.0, 1.0, below[0], below[1] + 10.0 / zoom])),
            ("segments".to_string(), DslValue::Array(Vec::new())),
            ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&DRAWING_ARTBOARD_LABEL.to_vec()))])),
            ("opacity".to_string(), DslValue::float(1.0)),
            ("blendMode".to_string(), DslValue::String("normal".to_string())),
            ("visible".to_string(), DslValue::Bool(true)),
            ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(hint.to_string())), ("size".to_string(), DslValue::float(12.0 / zoom)), ("fontFamily".to_string(), DslValue::String(semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta.catalog_family().to_string()))])),
        ]),
    ]
}

/// 📍️ The world points of the frame's handles.
fn crop_handles(crop: &crate::DrawingCropPreview, zoom: f64) -> [[f64; 2]; 9] {
    let [a, b, c, d, e, f] = crop.transform;
    semio_s_artifact_draw_drawing_geometry::handles::handle_points([0.0, 0.0, crop.size[0], crop.size[1]], zoom).map(|[x, y]| [a * x + c * y + e, b * x + d * y + f])
}

/// ↔️ The resize cursor the host shows over each handle, by the direction the handle points on screen.
fn crop_cursors(crop: &crate::DrawingCropPreview, zoom: f64) -> DslValue {
    let points = crop_handles(crop, zoom);
    let [a, b, c, d, _, _] = crop.transform;
    let x_length = a.hypot(b);
    let y_length = c.hypot(d);
    let x_axis = if x_length > 0.0 { [a / x_length, b / x_length] } else { [1.0, 0.0] };
    let y_axis = if y_length > 0.0 { [c / y_length, d / y_length] } else { [0.0, 1.0] };
    let directions = [[-1.0,-1.0],[0.0,-1.0],[1.0,-1.0],[1.0,0.0],[1.0,1.0],[0.0,1.0],[-1.0,1.0],[-1.0,0.0]];
    DslValue::Array(points.iter().take(8).zip(directions).map(|(&[x, y], [dx, dy])| {
        let turn = (dx * x_axis[1] + dy * y_axis[1]).atan2(dx * x_axis[0] + dy * y_axis[0]).rem_euclid(std::f64::consts::PI);
        let cursor = ["ew-resize", "nwse-resize", "ns-resize", "nesw-resize"][(turn / std::f64::consts::FRAC_PI_4).round() as usize % 4];
        DslValue::object([("x".to_string(), DslValue::float(x)), ("y".to_string(), DslValue::float(y)), ("radius".to_string(), DslValue::float(8.0 / zoom)), ("cursor".to_string(), DslValue::String(cursor.to_string()))])
    }).collect())
}

/// 👯️ The records of the copies an Alt-drag would place: every node the transformation moves, drawn over the untouched originals.
fn copy_records(base: &[semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'_>], copies: &[semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'_>]) -> Vec<DslValue> {
    base.iter().zip(copies).filter(|(original,copy)|original.transform!=copy.transform).enumerate().map(|(index,(_,copy))| {
        let mut record = semio_s_artifact_draw_drawing_scene::view::canvas_record(copy);
        if let DslValue::Object(fields) = &mut record {
            fields.retain(|(key,_)|key!="id");
            fields.push(("id".to_string(), DslValue::String(format!("overlay:copy:{index}:{}",copy.id))));
        }
        record
    }).collect()
}

/// 📐️ Formats one artboard edge length for the dimension label (integers stay bare).
fn format_artboard_dimension(value: f64) -> String {
    if (value - value.round()).abs() < 1e-6 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.2}")
    }
}

/// 🖼️ Artboard paper + `W × H` dimension label — drawn under document content.
fn artboard_scene_records(artboard: &DrawingArtboard) -> Vec<DslValue> {
    let width = artboard.width.max(1.0);
    let height = artboard.height.max(1.0);
    let segments = vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [width, 0.0] }, PathSegment::Line { to: [width, height] }, PathSegment::Line { to: [0.0, height] }, PathSegment::Close];
    let label = format!("{} × {}", format_artboard_dimension(width), format_artboard_dimension(height));
    let label_size = 12.0_f64;
    let label_x = (width * 0.5) - (label.len() as f64 * label_size * 0.28);
    vec![
        overlay_record("artboard:frame", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_ARTBOARD_FILL), DRAWING_ARTBOARD_STROKE, 1.0),
        DslValue::object([
            ("id".to_string(), DslValue::String("artboard:dimensions".to_string())),
            ("role".to_string(), DslValue::String("overlay".to_string())),
            ("transform".to_string(), semio_framework_value::ToValue::to_value(&vec![1.0_f64, 0.0, 0.0, 1.0, label_x, height + label_size * 0.35])),
            ("segments".to_string(), DslValue::Array(Vec::new())),
            ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&DRAWING_ARTBOARD_LABEL.to_vec()))])),
            ("opacity".to_string(), DslValue::float(1.0)),
            ("blendMode".to_string(), DslValue::String("normal".to_string())),
            ("visible".to_string(), DslValue::Bool(true)),
            ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(label)), ("size".to_string(), DslValue::float(label_size)), ("fontFamily".to_string(), DslValue::String(semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta.catalog_family().to_string()))])),
        ]),
    ]
}

/// 🎯️ How the keyboard cursor presses under `utility`: `click` places a point per Enter, `drag` holds from one Enter to the next;
/// `None` for the utilities that act on the selection from the keyboard.
pub fn keyboard_cursor_mode(utility: &str) -> Option<&'static str> {
    match utility {
        "pen" | "shapePolygon" | "text" | "eyedropper" | "trace" => Some("click"),
        "pencil" | "brush" | "eraser" => Some("drag"),
        utility if utility.starts_with("shape") => Some("drag"),
        _ => None,
    }
}

/// 🎯️ Projects the request-owned selection and the retained gesture preview into shared canvas paths.
pub fn project_scene(prepared: Option<&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>, revision: u32, document: &DrawingSnapshot, config: &config::DrawingCanvasWindowConfig, preview: &DrawingGesturePreview, active_utility: &str, selection: &[String], point_selection: &[String], options: &[String], labels: &semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels, frame: Option<semio_s_artifact_draw_drawing_scene_mounted::MountedFrame>) -> UiAssemblyResult<Canvas2dScene> {
    let mut picture=window_picture::WindowPicture::default();
    let mut scene=project(prepared,revision,document,config,preview,active_utility,selection,point_selection,options,labels,frame,&mut picture,false,None)?;
    scene.layers_json=picture.manifest.inline();
    Ok(scene)
}

/// 🗺️ Projects the current canvas with the authored layers retained in this window's picture.
#[allow(clippy::too_many_arguments)]
fn project(prepared: Option<&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>, revision: u32, document: &DrawingSnapshot, config: &config::DrawingCanvasWindowConfig, preview: &DrawingGesturePreview, active_utility: &str, selection: &[String], point_selection: &[String], options: &[String], labels: &semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels, frame: Option<semio_s_artifact_draw_drawing_scene_mounted::MountedFrame>, picture: &mut window_picture::WindowPicture, shared: bool, source: Option<(semio_s_artifact_draw_drawing_scene::identity::SceneIdentity, bool)>) -> UiAssemblyResult<Canvas2dScene> {
    let plan=prepared.map(|scene|&scene.plan);
    let moved=preview.transformation.as_ref().filter(|(ids,_)|shared&&!preview.duplicate&&ids.len()>DRAWING_SHARED_MOVE_LIMIT);
    let changes=prepared.and_then(semio_s_artifact_draw_drawing_scene_mounted::changes_of);
    let state=source.map(|(document,fresh)|window_picture::PictureState {
        document,
        visual: changes.as_ref().map(|(build,_,_)|*build),
        revision,
        fresh,
    });
    picture.derive(prepared,changes.as_ref(),document,state);
    let outline_words = [labels.outline_label.as_str(), active_utility];
    let outlined_page = if picture.memo.kept_outline(state, outline_words, selection, point_selection, options).is_some() {
        Vec::new()
    } else {
        outline::outline_page(&picture.index, selection, options)
    };
    let dragged_layers=preview.node_translation.iter().flat_map(|movement|movement.targets.iter().map(|target|target.layer_id.to_string_owner())).collect::<Vec<_>>();
    let entered_group = crate::entered_group(document, selection);
    let mut wanted=outlined_page.iter().map(String::as_str).collect::<std::collections::HashSet<_>>();
    wanted.extend(entered_group.as_deref());
    if moved.is_none() {
        wanted.extend(selection.iter().map(String::as_str));
        wanted.extend(preview.transformation.iter().flat_map(|(ids,_)|ids.iter().map(String::as_str)));
    }
    wanted.extend(dragged_layers.iter().map(String::as_str));
    wanted.extend(preview.gradient.iter().map(|(layer_id,_,_)|layer_id.as_str()));
    wanted.extend(preview.text_path.iter().map(|(layer_id,_)|layer_id.as_str()));
    wanted.extend(preview.text_edit.iter().filter_map(|edit|edit.layer_id.as_deref()));
    let (handle_bounds, selection_bounds) = picture.memo.selection_extents(state, selection, || {
        let Some(scene) = prepared else { return Ok((None, None)); };
        semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_extents(scene, selection)
            .map_err(|error| semio_plugin::PluginAssemblyError::new("drawing.geometry.selection", error.to_string()))
    })?;
    let all = !shared || !config.framed && match config.fit_scope.as_str() {
        "artboard" => false,
        "drawing" => true,
        "selection" => selection_bounds.is_none(),
        _ => frame.is_none(),
    };
    wanted.extend(preview.crop.iter().map(|crop|crop.layer_id.as_str()));
    let previews=preview.effect.iter().filter_map(|edit|match edit{
        semio_s_artifact_draw_drawing_mutations::DrawingMutation::ReplaceLayerCompositing(edit)=>Some(semio_s_artifact_draw_drawing_scene::view::ScopePreview{layer_id:edit.layer_id.to_string(),compositing:Some(edit.compositing.clone()),opacity:None}),
        semio_s_artifact_draw_drawing_mutations::DrawingMutation::SetLayerOpacity(edit)=>Some(semio_s_artifact_draw_drawing_scene::view::ScopePreview{layer_id:edit.layer_id.to_string(),compositing:None,opacity:Some(edit.opacity)}),
        _=>None,
    }).collect::<Vec<_>>();
    if let Some(plan)=plan.filter(|_|!previews.is_empty()) {
        for layer in previews.iter().filter_map(|preview|plan.nodes.iter().find(|node|node.id==preview.layer_id)) {
            wanted.extend(plan.nodes.iter().filter(|node|node.source_path.starts_with(&layer.source_path)).map(|node|node.id.as_str()));
        }
    }
    let views=|transformation:Option<&(Vec<String>,[f64;6])>|match plan{Some(plan) if all=>semio_s_artifact_draw_drawing_scene::view::nodes(plan,transformation),Some(plan)=>semio_s_artifact_draw_drawing_scene::view::nodes_of(plan,transformation,&wanted),None=>Ok(Vec::new())};
    let effected=match plan{Some(plan) if !previews.is_empty()=>semio_s_artifact_draw_drawing_scene::view::preview_scopes(plan,&if all{semio_s_artifact_draw_drawing_scene::view::nodes(plan,None)}else{semio_s_artifact_draw_drawing_scene::view::nodes_of(plan,None,&wanted)}.map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas",error.to_string()))?,&previews),_=>Vec::new()};
    let stroke_preview = preview.gradient.as_ref().and_then(|(id, slot, paint)| {
        if *slot != DrawingPaintSlot::Stroke { return None; }
        let layer = semio_s_artifact_draw_drawing_model::find_drawing_layer(document, id)?;
        let mut stroke = semio_s_artifact_draw_drawing_model::layer_base(layer).attributes.stroke.as_ref()?.clone();
        stroke.paint = Some(paint.clone());
        Some(stroke)
    });
    let mut scene_nodes=match plan{Some(_)=>views(preview.transformation.as_ref().filter(|_|!preview.duplicate&&moved.is_none())).map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas",error.to_string()))?,None=>Vec::new()};
    let selected_bounds=handle_bounds.map(|[x,y,r,b]|[x,y,r-x,b-y]);
    if let Some(movement)=&preview.node_translation {
        let outlined=scene_nodes.windows(2).filter(|pair|pair[0].id==pair[1].id&&movement.targets.iter().any(|target|target.layer_id==pair[0].id)).map(|pair|pair[0].id).collect::<std::collections::BTreeSet<_>>();
        let mut steps=semio_s_artifact_draw_drawing_scene::decoration::DECORATION_PREVIEW_STEPS;
        let mut at=0;
        while at<scene_nodes.len() {
            let node=&mut scene_nodes[at];
            at+=1;
            let points=movement.targets.iter().filter(|target|target.layer_id==node.id).map(|target|semio_s_artifact_draw_drawing_geometry::editing::PathPointRef {index:target.index,point:target.point}).collect::<Vec<_>>();
            if points.is_empty() {continue;}
            if let Ok(segments)=semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_points(node.segments.iter(),&points,node.transform,movement.delta) {node.segments=std::borrow::Cow::Owned(segments);}
            if !outlined.contains(node.id) {continue;}
            let Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path))=semio_s_artifact_draw_drawing_model::find_drawing_layer(document,node.id) else {continue;};
            let Some(stroke)=path.base.attributes.stroke.as_ref() else {continue;};
            let rule=if node.fill_rule==Some("evenodd") {semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Evenodd} else {semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero};
            let (centred,overlay)=semio_s_artifact_draw_drawing_scene::decoration::preview_decoration(&node.segments,node.transform,&rule,stroke,&mut steps).map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.decoration",error.to_string()))?;
            node.stroke=centred.then_some(stroke);
            if overlay.is_empty() {scene_nodes.remove(at);} else {scene_nodes[at].segments=std::borrow::Cow::Owned(overlay);at+=1;}
        }
    }
    if let Some((layer_id, slot, paint)) = &preview.gradient {
        apply_gradient_preview(&mut scene_nodes, layer_id, *slot, paint, stroke_preview.as_ref());
    }
    if let (Some((layer_id,path)),Some(crate::DrawingGrab::TextPath { baseline, .. }))=(&preview.text_path,&preview.context.grab) {
        if let Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Text(text))=semio_s_artifact_draw_drawing_model::find_drawing_layer(document,layer_id) {
            if let Ok(segments)=semio_s_artifact_draw_drawing_scene::text::layout_path_text(&text.content.to_string_owner(),text.font_family,text.typography,[text.x,text.y],text.size,&baseline.line,path) {
                for node in &mut scene_nodes {
                    if node.id==layer_id.as_str()&&(node.fill.is_some()||node.stroke.is_some()) {node.segments=std::borrow::Cow::Owned(segments.clone());}
                }
            }
        }
    }
    let cropped=preview.crop.as_ref().and_then(|crop|{
        let node=scene_nodes.iter_mut().find(|node|node.id==crop.layer_id.as_str()&&node.image.is_some())?;
        let (asset,_,_)=node.image?;
        node.transform=crop.transform;
        node.image=Some((asset,crop.size[0],crop.size[1]));
        node.crop=crop.crop;
        Some((crop,asset))
    });
    let artboard = frame.map(|frame|DrawingArtboard{width:frame.dimensions[0],height:frame.dimensions[1]}).unwrap_or_else(||{let [width,height]=picture.artboard(document);DrawingArtboard{width,height}});
    let typed=preview.text_edit.as_ref().and_then(|edit|edit.layer_id.as_deref());
    let draft=preview.text_edit.as_ref().and_then(|edit|edit.placed_layout(document).ok());
    let previewed=preview.transformation.is_some()&&moved.is_none()||preview.node_translation.is_some()||preview.gradient.is_some()||preview.text_path.is_some()||typed.is_some()||cropped.is_some()||!effected.is_empty();
    let base_nodes=match plan{Some(_) if previewed=>Some(views(None).map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas",error.to_string()))?),_=>None};
    let drafted=match (typed,&draft) { (Some(layer_id),Some(draft))=>draft_nodes(&mut scene_nodes,document,layer_id,&draft.segments)?, _=>false };
    semio_s_artifact_draw_drawing_scene::view::apply_preview_scopes(&mut scene_nodes,&effected);
    let mut records: Vec<DslValue> = Vec::new();
    let mut meta = vec![("id".to_string(), DslValue::String("meta:utility".to_string())), ("role".to_string(), DslValue::String("meta".to_string())), ("utility".to_string(), DslValue::String(active_utility.to_string()))];
    let document_owner = format!("{}:{}", preview.instance, document.id.to_string_owner());
    if let Some((_, build)) = state {
        meta.push(("rasterOwner".to_string(), DslValue::String(format!("{build}:{document_owner}"))));
    }
    meta.push(("document".to_string(), DslValue::String(document_owner)));
    if config.grid_visible { meta.push(("grid".to_string(), DslValue::object([("spacing".to_string(), DslValue::float(config.grid_spacing)), ("above".to_string(), DslValue::String("artboard:frame".to_string()))]))); }
    if config.rulers_visible { meta.push(("rulers".to_string(), DslValue::Bool(true))); }
    meta.push(("pick".to_string(), DslValue::object([("domainId".to_string(), DslValue::String(DRAWING_INTERACTION_DOMAIN.to_string())), ("granularity".to_string(), DslValue::String(DRAWING_INTERACTION_GRANULARITY.to_string()))])));
    if preview.phase == DrawingGesturePreviewPhase::Draft { meta.push(("gesture".to_string(), DslValue::Bool(true))); }
    if !effected.is_empty() { meta.push(("effectDraft".to_string(), DslValue::Bool(true))); }
    if !shared { meta.push(("selectionIds".to_string(), DslValue::Array(selection.iter().cloned().map(DslValue::String).collect()))); }
    if prepared.is_some() { meta.push(("selectionBounds".to_string(), selection_bounds.map_or(DslValue::Null, |bounds| DslValue::Array(bounds.into_iter().map(DslValue::float).collect())))); }
    if !selection.is_empty() && active_utility.starts_with("select") { meta.push(("gestureCycle".to_string(), DslValue::Bool(true))); }
    if active_utility=="text" { meta.push(("textAhead".to_string(), DslValue::Bool(true))); }
    if preview.text_edit.is_none() && active_utility.starts_with("select") {
        let boxes = picture.memo.text_targets(state.map(|key| key.document), document);
        if !boxes.is_empty() {
            meta.push(("textBoxes".into(), DslValue::Array(boxes.iter().map(|bounds| {
                DslValue::Array(bounds.iter().copied().map(DslValue::float).collect())
            }).collect())));
        }
    }
    if let Some(edit)=&preview.text_edit { meta.push(("textEdit".to_string(), edit.overlay(document, draft.as_ref()))); }
    if let Some((crop,_))=cropped { meta.push(("cursors".to_string(), crop_cursors(crop,config.viewport.zoom.max(1e-6)))); }
    if let Some(mode)=keyboard_cursor_mode(active_utility) { meta.push(("keyboardCursor".to_string(), DslValue::object([("mode".to_string(), DslValue::String(mode.to_string())), ("finish".to_string(), DslValue::String("canvasCommitDraft".to_string())), ("escape".to_string(), DslValue::String("app".to_string()))]))); }
    let selection_outline=picture.memo.outline(state, outline_words, selection, point_selection, options, || outline::canvas_outline_indexed(document, labels, active_utility, selection, point_selection, options, &scene_nodes, &picture.index));
    let mut head=Vec::new();
    if shared { records.push(DslValue::object(meta)); } else { head.push(DslValue::object(meta)); }
    head.extend(artboard_scene_records(&artboard));
    picture.update(prepared,changes,document.layers.len(),&head,if shared{selection}else{&[]})?;
    if let Some((ids,matrix))=moved {
        records.push(DslValue::object([("id".to_string(),DslValue::String("meta:moved".to_string())),("role".to_string(),DslValue::String("move".to_string())),("ids".to_string(),DslValue::Array(ids.iter().cloned().map(DslValue::String).collect())),("matrix".to_string(),semio_framework_value::ToValue::to_value(&matrix.to_vec()))]));
    }
    if let Some(base)=&base_nodes { records.extend(replacement_records(base,&scene_nodes)); }
    if let Some((crop,asset))=cropped { records.extend(crop_overlay_records(crop,asset,config.viewport.zoom.max(1e-6),labels.image_crop_hint.as_str())); }
    if let (Some(edit),Some(draft))=(&preview.text_edit,&draft) { if !drafted { records.push(draft_text_record(edit.transform,&draft.segments,edit.color)); } }
    if let (true,Some(plan),Some(base))=(preview.duplicate,plan,&base_nodes) {
        let copies=semio_s_artifact_draw_drawing_scene::view::nodes(plan,preview.transformation.as_ref()).map_err(|error|semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas",error.to_string()))?;
        records.extend(copy_records(base,&copies));
    }
    let chosen=selection.iter().map(String::as_str).collect::<std::collections::HashSet<_>>();
    if active_utility=="editNodes"&&chosen.len()<=DRAWING_OVERLAY_NODE_LIMIT {
        let zoom=config.viewport.zoom.max(1e-6);
        let mut overlaid=std::collections::BTreeSet::new();
        for node in scene_nodes.iter().filter(|node|chosen.contains(node.id)&&overlaid.insert(node.id)) {
            if !matches!(semio_s_artifact_draw_drawing_model::find_drawing_layer(document,&node.id),Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(_))) || semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,&node.id) {continue;}
            let [a,b,c,d,e,f]=node.transform;
            let world=|point:[f64;2]|[a*point[0]+c*point[1]+e,b*point[0]+d*point[1]+f];
            let selected=point_selection.iter().filter_map(|id|semio_s_artifact_draw_drawing_editor_interaction::points::parse_point_id(id)).filter(|point|point.layer_id==node.id).collect::<Vec<_>>();
            let geometry=if selected.is_empty() {None} else {match semio_s_artifact_draw_drawing_model::find_drawing_layer(document,&node.id) {Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path))=>semio_s_artifact_draw_drawing_editor_interaction::points::geometry_id(&path.segments),_=>None}};
            let selected_point=|index,point|selected.iter().any(|reference|reference.index==index && reference.point==point && Some(reference.geometry)==geometry.as_deref());
            let mut anchors=Vec::new();let mut controls=Vec::new();let mut stems=Vec::new();
            let mut selected_anchors=Vec::new();let mut selected_controls=Vec::new();
            let mut previous=[0.0,0.0];let mut start=previous;
            for (index,segment) in node.segments.iter().enumerate() {
                let to=match segment {PathSegment::Move {to}|PathSegment::Line {to}|PathSegment::Quad {to,..}|PathSegment::Cubic {to,..}|PathSegment::Arc {to,..}=>*to,PathSegment::Close=>{previous=start;continue;}};
                let mut control=|point:[f64;2],anchor:[f64;2],kind| {
                    let [x,y]=world(point);let radius=4.0/zoom;
                    let target=if selected_point(index,kind) {&mut selected_controls} else {&mut controls};
                    target.extend([PathSegment::Move {to:[x,y-radius]},PathSegment::Line {to:[x+radius,y]},PathSegment::Line {to:[x,y+radius]},PathSegment::Line {to:[x-radius,y]},PathSegment::Close]);
                    stems.extend([PathSegment::Move {to:world(anchor)},PathSegment::Line {to:[x,y]}]);
                };
                match segment {
                    PathSegment::Move {..}=>start=to,
                    PathSegment::Quad {ctrl,..}=>{control(*ctrl,previous,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control1);stems.extend([PathSegment::Move {to:world(*ctrl)},PathSegment::Line {to:world(to)}]);},
                    PathSegment::Cubic {ctrl1,ctrl2,..}=>{control(*ctrl1,previous,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control1);control(*ctrl2,to,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Control2);},
                    _=>{},
                }
                let [x,y]=world(to);let radius=4.0/zoom;
                let target=if selected_point(index,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor) {&mut selected_anchors} else {&mut anchors};
                target.extend([PathSegment::Move {to:[x-radius,y-radius]},PathSegment::Line {to:[x+radius,y-radius]},PathSegment::Line {to:[x+radius,y+radius]},PathSegment::Line {to:[x-radius,y+radius]},PathSegment::Close]);
                previous=to;
            }
            let identity=[1.0,0.0,0.0,1.0,0.0,0.0];
            records.push(overlay_record(&format!("overlay:node:{}:stems",node.id),identity,&stems,None,DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:controls",node.id),identity,&controls,Some([1.0;4]),DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:anchors",node.id),identity,&anchors,Some([1.0;4]),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:selected-controls",node.id),identity,&selected_controls,Some(DRAWING_OVERLAY_MARQUEE_STROKE),DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record(&format!("overlay:node:{}:selected-anchors",node.id),identity,&selected_anchors,Some(DRAWING_OVERLAY_SELECTION_STROKE),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
        }
    }
    if active_utility=="selectDirect"&&preview.text_edit.is_none()&&preview.crop.is_none() {
        if let Some(bounds)=selected_bounds {
            let [x,y,w,h]=bounds;
            let transform=preview.transformation.as_ref().map_or([1.0,0.0,0.0,1.0,0.0,0.0],|(_,matrix)|*matrix);
            let zoom=config.viewport.zoom.max(1e-6);
            let outline=vec![PathSegment::Move {to:[x,y]},PathSegment::Line {to:[x+w,y]},PathSegment::Line {to:[x+w,y+h]},PathSegment::Line {to:[x,y+h]},PathSegment::Close];
            records.push(overlay_record("overlay:selection-bounds",transform,&outline,None,DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            let points=semio_s_artifact_draw_drawing_geometry::handles::handle_points(bounds,zoom);
            let connector=vec![PathSegment::Move {to:points[1]},PathSegment::Line {to:points[8]}];
            records.push(overlay_record("overlay:rotation-stem",transform,&connector,None,DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            for (index,point) in points.into_iter().enumerate() {
                let [a,b,c,d,e,f]=transform;
                let [cx,cy]=[a*point[0]+c*point[1]+e,b*point[0]+d*point[1]+f];
                let radius=4.0/zoom;
                let square=vec![PathSegment::Move {to:[cx-radius,cy-radius]},PathSegment::Line {to:[cx+radius,cy-radius]},PathSegment::Line {to:[cx+radius,cy+radius]},PathSegment::Line {to:[cx-radius,cy+radius]},PathSegment::Close];
                records.push(overlay_record(&format!("overlay:transform-handle:{index}"),[1.0,0.0,0.0,1.0,0.0,0.0],&square,Some([1.0,1.0,1.0,1.0]),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
            }
        }
        if preview.transformation.is_none() {
            records.extend(gradient_overlay_records(document,&scene_nodes,selection,options,preview,config.viewport.zoom.max(1e-6)));
            records.extend(text_path_overlay_records(document,preview,selection,config.viewport.zoom.max(1e-6)));
        }
    }
    if let Some(group) = &entered_group {
        let members=crate::group_members(document,group);
        let world=crate::layer_world_matrix(document,group);
        if let Some(inverse)=semio_s_artifact_draw_drawing_geometry::inverse(world) {
            let local=scene_nodes.iter().filter(|node|members.contains(&*node.id)).flat_map(|node|{
                let segments:Vec<PathSegment>=node.segments.iter().cloned().collect();
                let into=semio_s_artifact_draw_drawing_geometry::multiply(inverse,node.transform);
                crate::contours(&segments).into_iter().flatten().map(move|point|crate::placed_point(into,point))
            });
            if let Some(corners)=crate::transformed_box(local,world) {
                let ring=|points:[[f64;2];4]|[PathSegment::Move {to:points[0]},PathSegment::Line {to:points[1]},PathSegment::Line {to:points[2]},PathSegment::Line {to:points[3]},PathSegment::Close];
                let far=DRAWING_VEIL_EXTENT;
                let veil=[ring([[-far,-far],[far,-far],[far,far],[-far,far]]),ring(corners)].concat();
                records.insert(0,overlay_record("overlay:entered-group",[1.0,0.0,0.0,1.0,0.0,0.0],&veil,Some(DRAWING_OVERLAY_VEIL_FILL),[0.0;4],0.0));
            }
        }
    }
    if preview.phase == DrawingGesturePreviewPhase::Marquee {
        let ctx = &preview.context;
        let x = ctx.start[0].min(ctx.cursor[0]);
        let y = ctx.start[1].min(ctx.cursor[1]);
        let width = (ctx.cursor[0] - ctx.start[0]).abs();
        let height = (ctx.cursor[1] - ctx.start[1]).abs();
        let segments = if ctx.method == "lasso" {
            let mut segments=ctx.points.iter().enumerate().map(|(index,point)| if index==0 { PathSegment::Move { to: *point } } else { PathSegment::Line { to: *point } }).collect::<Vec<_>>();
            segments.push(PathSegment::Line { to: ctx.cursor });
            segments.push(PathSegment::Close);
            segments
        } else { vec![PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [x + width, y] }, PathSegment::Line { to: [x + width, y + height] }, PathSegment::Line { to: [x, y + height] }, PathSegment::Close] };
        records.push(overlay_record("overlay:marquee", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_OVERLAY_MARQUEE_FILL), DRAWING_OVERLAY_MARQUEE_STROKE, 1.0));
    } else if preview.phase == DrawingGesturePreviewPhase::Shape {
        let ctx = &preview.context;
        let (start, end) = constrain_drag(&ctx.utility, ctx.start, ctx.cursor, ctx.constrained, ctx.centered);
        let segments = generator_segments(&ctx.utility, start, end, config.generator_options()).unwrap_or_else(|| shape_preview_segments(&ctx.utility, start, end).iter().cloned().collect());
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_OVERLAY_SELECTION_FILL), DRAWING_OVERLAY_SELECTION_STROKE, 1.5));
    } else if preview.phase == DrawingGesturePreviewPhase::Sketch {
        let segments = preview.context.sketch.as_ref().map(sketch_preview_segments).unwrap_or_default();
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, None, DRAWING_OVERLAY_SELECTION_STROKE, 1.5));
    } else if preview.phase == DrawingGesturePreviewPhase::Paint {
        let ring = preview.context.brush.as_ref().map(BrushStroke::outline).unwrap_or_default();
        let mut segments = ring.iter().enumerate().map(|(index, &to)| if index == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).collect::<Vec<_>>();
        if !segments.is_empty() { segments.push(PathSegment::Close); }
        let fill = if preview.context.utility == "eraser" { DRAWING_OVERLAY_MARQUEE_FILL } else { DRAWING_OVERLAY_SELECTION_FILL };
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(fill), DRAWING_OVERLAY_SELECTION_STROKE, 1.0));
    } else if preview.phase == DrawingGesturePreviewPhase::Draft {
        let ctx = &preview.context;
        let segments = draft_preview_segments(ctx, preview.pressed);
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(DRAWING_OVERLAY_SELECTION_FILL), DRAWING_OVERLAY_SELECTION_STROKE, 1.5));
        if ctx.utility == "pen" {
            let zoom=config.viewport.zoom.max(1e-6);
            let square=|[x,y]:[f64;2],radius:f64|[PathSegment::Move {to:[x-radius,y-radius]},PathSegment::Line {to:[x+radius,y-radius]},PathSegment::Line {to:[x+radius,y+radius]},PathSegment::Line {to:[x-radius,y+radius]},PathSegment::Close];
            let (mut stems,mut controls,mut anchors)=(Vec::new(),Vec::new(),Vec::new());
            for anchor in pen_anchors(ctx) {
                for handle in [anchor.incoming,anchor.outgoing] {
                    if handle!=anchor.point {
                        stems.extend([PathSegment::Move {to:anchor.point},PathSegment::Line {to:handle}]);
                        controls.extend(square(handle,3.0/zoom));
                    }
                }
                anchors.extend(square(anchor.point,4.0/zoom));
            }
            let identity=[1.0,0.0,0.0,1.0,0.0,0.0];
            records.push(overlay_record("overlay:pen:stems",identity,&stems,None,DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record("overlay:pen:controls",identity,&controls,Some([1.0;4]),DRAWING_OVERLAY_MARQUEE_STROKE,1.0/zoom));
            records.push(overlay_record("overlay:pen:anchors",identity,&anchors,Some([1.0;4]),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
        }
    }
    if let Some(hint) = preview.pen_hint {
        let zoom=config.viewport.zoom.max(1e-6);
        let ([x,y],r)=(hint.at,7.0/zoom);
        let line=|from:[f64;2],to:[f64;2]|[PathSegment::Move {to:from},PathSegment::Line {to}];
        let ring=|points:[[f64;2];4]|vec![PathSegment::Move {to:points[0]},PathSegment::Line {to:points[1]},PathSegment::Line {to:points[2]},PathSegment::Line {to:points[3]},PathSegment::Close];
        let segments=match hint.kind {
            DrawingPenHintKind::Close=>ring([[x-r,y-r],[x+r,y-r],[x+r,y+r],[x-r,y+r]]),
            DrawingPenHintKind::Convert=>ring([[x,y-r],[x+r,y],[x,y+r],[x-r,y]]),
            DrawingPenHintKind::Add=>[line([x-r,y],[x+r,y]),line([x,y-r],[x,y+r])].concat(),
            DrawingPenHintKind::Remove=>[line([x-r,y-r],[x+r,y+r]),line([x-r,y+r],[x+r,y-r])].concat(),
        };
        records.push(overlay_record("overlay:pen:hint",[1.0,0.0,0.0,1.0,0.0,0.0],&segments,None,DRAWING_OVERLAY_SELECTION_STROKE,2.0/zoom));
    }
    if !preview.guides.is_empty() {
        let zoom=config.viewport.zoom.max(1e-6);
        let segments=preview.guides.iter().flat_map(|&[x1,y1,x2,y2]|[PathSegment::Move {to:[x1,y1]},PathSegment::Line {to:[x2,y2]}]).collect::<Vec<_>>();
        records.push(overlay_record("overlay:snap-guides",[1.0,0.0,0.0,1.0,0.0,0.0],&segments,None,DRAWING_OVERLAY_GUIDE_STROKE,1.0/zoom));
    }
    for (index,segments) in preview.outlines.iter().enumerate() {
        records.push(overlay_record(&format!("overlay:path-preview:{index}"),[1.0,0.0,0.0,1.0,0.0,0.0],segments,None,DRAWING_OVERLAY_SELECTION_STROKE,1.5/config.viewport.zoom.max(1e-6)));
    }
    records.extend(peer_records(prepared,&preview.peers,config.viewport.zoom.max(1e-6))?);
    let mut scene=Canvas2dScene::base(config.viewport.x,config.viewport.y,config.viewport.zoom,String::new());
    scene.overlay_layers_json=Some(semio_framework_pack_json::to_json_string(&records));
    scene.selection_outline_json=Some(semio_framework_pack_json::to_json_string(&selection_outline));
    if !config.framed{
        let initial=||frame.map_or_else(||semio_s_artifact_draw_drawing_scene::view::bounds(document.artboard.as_ref(),&scene_nodes),|frame|frame.bounds);
        let drawing=||semio_s_artifact_draw_drawing_scene::view::bounds(None,&scene_nodes);
        let bounds=match config.fit_scope.as_str() {
            "artboard"=>[0.0,0.0,artboard.width,artboard.height],
            "drawing"=>drawing(),
            "selection"=>selection_bounds.unwrap_or_else(drawing),
            _=>initial(),
        };
        let revision=if config.fit_sequence==0 {revision} else {0x8000_0000|(config.fit_sequence as u32&0x7fff_ffff)};
        scene.framing=Some(semio_plugin::Canvas2dFraming{revision,bounds,padding:48.0});
    }
    Ok(scene)
}

/// 🚧️ Projects a localized preparation limit for this editor canvas.
pub fn render_excess(excess:semio_s_artifact_draw_drawing_scene_mounted::excess::SceneExcess,config:&config::DrawingCanvasWindowConfig,view:&semio_plugin::ViewModel)->UiAssemblyResult<BuiltNode>{
    let [en,de]=excess.messages();
    let scene=semio_s_artifact_draw_drawing_scene_mounted::excess::excess_scene(semio_plugin::surface_name(view.locale,&en,&de),[config.viewport.x,config.viewport.y,config.viewport.zoom]);
    scene_surface(DRAWING_PLAY_SURFACE_ID,semio_ui_contract::SurfaceKind::Canvas2d,&scene,semio_plugin::surface_name(view.locale,"Drawing canvas","Zeichenfläche"),None)
}

/// 🖼️ Publishes the exact mounted raster lane with the editor's interactive scene.
pub fn render<S:semio_plugin::ScenePageSegment>(prepared:Option<&semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene>,revision:u32,document:&DrawingSnapshot,config:&config::DrawingCanvasWindowConfig,preview:&DrawingGesturePreview,active_utility:&str,selection:&[String],point_selection:&[String],options:&[String],raster:Option<(&semio_framework_value::paged::PagedBytes<{usize::MAX}>,u64,&[S])>,frame:Option<([f64;2],[f64;4])>,view:&semio_plugin::ViewModel,source:Option<(semio_s_artifact_draw_drawing_scene::identity::SceneIdentity,bool)>)->UiAssemblyResult<BuiltNode>{
    if raster.is_some()!=frame.is_some()||raster.is_some()&&prepared.is_none()||raster.is_none()&&prepared.is_some_and(|scene|scene.plan.nodes.iter().any(|node|matches!(&node.content,semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent::Image{..}))){return Err(semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas","Raster scene publication required"))}
    let labels=semio_plugin::resolve_labels::<semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels>(view);
    let mounted=frame.map(|(dimensions,bounds)|semio_s_artifact_draw_drawing_scene_mounted::MountedFrame{dimensions,bounds});
    let name=semio_plugin::surface_name(view.locale,"Drawing canvas","Zeichenfläche");
    let requests=semio_plugin::WindowResourceRequests::scene(view,DRAWING_PLAY_BODY_COMPOSITE);
    let shared=requests.as_ref().is_some_and(semio_plugin::WindowResourceRequests::receives_content);
    let project_window = |picture: &mut window_picture::WindowPicture| {
        let scene=project(prepared,revision,document,config,preview,active_utility,selection,point_selection,options,labels,mounted,picture,shared,source)?;
        let Some((lane,digest,segments))=raster else{return semio_plugin::canvas_manifest_surface(DRAWING_PLAY_SURFACE_ID,scene,&picture.manifest,name,requests.as_ref())};
        let requests=requests.as_ref().ok_or_else(||semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas","Raster scene page receiver required"))?;
        semio_plugin::canvas_manifest_raster_surface(DRAWING_PLAY_SURFACE_ID,scene,&picture.manifest,semio_plugin::Canvas2dSceneLane::RasterSources,lane,digest,segments,name,requests)
    };
    let (Some((source,_)), Some(window)) = (source.filter(|(identity,_)|identity.instance!=0&&prepared.is_some()), view.window_id.as_ref()) else {
        return project_window(&mut window_picture::WindowPicture::default());
    };
    window_cache::project(source.instance, window, project_window)
}

#[cfg(test)]
mod tests{
 #[test]
 fn gradient_preview_targets_the_authored_fill_or_stroke_even_with_a_decorated_outline() {
    use semio_s_artifact_draw_drawing_model::{FillStyle, StrokeStyle};
    use semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/stroke-gradient-preview.json")).unwrap();
    let fill: FillStyle = serde_json::from_value(fixture["fill"].clone()).unwrap();
    let stroke: StrokeStyle = serde_json::from_value(fixture["stroke"].clone()).unwrap();
    let paint: FillStyle = serde_json::from_value(fixture["dragged"].clone()).unwrap();
    let mut preview = stroke.clone();
    preview.paint = Some(paint.clone());
    let node = |id, fill, stroke| PreparedSceneNode {
        id, fill, stroke, groups: &[], transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], segments: std::borrow::Cow::Borrowed(&[]),
        opacity: 1.0, blend_mode: "normal", visible: true, fill_rule: None, image: None, crop: None,
    };
    let mut nodes = [node("target", Some(&fill), Some(&stroke)), node("target", stroke.paint.as_ref(), None), node("neighbor", Some(&fill), None)];
    apply_gradient_preview(&mut nodes, "target", DrawingPaintSlot::Stroke, &paint, Some(&preview));
    assert_eq!(nodes[0].fill, Some(&fill));
    assert_eq!(nodes[0].stroke, Some(&preview));
    assert_eq!(nodes[0].stroke.unwrap().width, stroke.width);
    assert_eq!(nodes[1].fill, Some(&paint));
    assert_eq!(nodes[2].fill, Some(&fill));
    apply_gradient_preview(&mut nodes, "target", DrawingPaintSlot::Fill, stroke.paint.as_ref().unwrap(), None);
    assert_eq!(nodes[0].fill, stroke.paint.as_ref());
    assert_eq!(nodes[1].fill, Some(&paint));
 }

 use super::*;
 #[test]
 fn crop_corner_cursor_tracks_transform_without_frame_aspect_bias() {
  for (size, transform, expected) in [
   ([200.0,40.0], [1.0,0.0,0.0,1.0,0.0,0.0], "nwse-resize"),
   ([40.0,200.0], [1.0,0.0,0.0,1.0,0.0,0.0], "nwse-resize"),
   ([200.0,40.0], [0.0,1.0,-1.0,0.0,0.0,0.0], "nesw-resize"),
   ([200.0,40.0], [-1.0,0.0,0.0,1.0,0.0,0.0], "nesw-resize"),
   ([200.0,40.0], [3.0,0.0,0.0,0.2,0.0,0.0], "nwse-resize"),
   ([200.0,40.0], [0.9271838545667874,0.374606593415912,-0.374606593415912,0.9271838545667874,0.0,0.0], "nwse-resize"),
   ([200.0,40.0], [0.9205048534524404,0.39073112848927377,-0.39073112848927377,0.9205048534524404,0.0,0.0], "ns-resize"),
  ] {
   let crop = crate::DrawingCropPreview { layer_id: String::new(), transform, size, crop: None, source: [0.0; 4] };
   let DslValue::Array(zones) = crop_cursors(&crop, 1.0) else { panic!("expected cursor zones") };
   let DslValue::Object(fields) = &zones[0] else { panic!("expected cursor zone") };
   assert!(fields.iter().any(|(key,value)| key == "cursor" && matches!(value, DslValue::String(cursor) if cursor == expected)));
  }
 }


 #[test]
 fn fit_selection_frames_locked_artwork_without_giving_it_edit_handles() {
     use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent, DocumentSceneNode, DocumentScenePlan};
     use semio_s_artifact_draw_drawing_scene_paint::scene::{PreparedGeometry, PreparedPaint, PreparedScene};
     use semio_s_artifact_draw_drawing_model::{FillStyle, fill_rule::FillRule, create_layer_by_kind, identity::DrawingIdentity, layer_base_mut};
     let law: serde_json::Value = serde_json::from_str(include_str!("🗺️window-picture/🧪️authority/🔣️.json")).unwrap();
     let law = &law["selectionFit"];
     let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
     let mut document = DrawingSnapshot::default();
     let mut scene = PreparedScene { plan: DocumentScenePlan::default(), geometry: Vec::new(), flatness: 0.001, counts: Default::default() };
     for (index, row) in law["artwork"].as_array().unwrap().iter().enumerate() {
         let id = row["id"].as_str().unwrap();
         let locked = row["locked"].as_bool().unwrap();
         let mut layer = create_layer_by_kind(DrawingIdentity::admit(id.to_owned().into()).unwrap(), "path");
         layer_base_mut(&mut layer).locked = locked;
         document.layers.push(layer);
         let [x, y, right, bottom]: [f64; 4] = serde_json::from_value(row["bounds"].clone()).unwrap();
         let segments = vec![PathSegment::Move { to: [x,y] }, PathSegment::Line { to: [right,y] }, PathSegment::Line { to: [right,bottom] }, PathSegment::Line { to: [x,bottom] }, PathSegment::Close];
         scene.plan.nodes.push(DocumentSceneNode {
             source_path: vec![index as u16], locked_ancestors: locked as u32, id: id.into(), groups: Vec::new(),
             transform: identity, opacity: 1.0, blend_mode: "normal".into(), visible: true,
             content: DocumentSceneContent::Path { segments, fill_rule: FillRule::Nonzero, fill: Some(FillStyle::Solid { color: [0.0,0.0,0.0,1.0] }), stroke: None },
         });
         let bounds = Some([x,y,right,bottom]);
         scene.geometry.push(PreparedGeometry { geometry_bounds: bounds, bounds, paint: PreparedPaint::Empty });
     }
     let config = config::DrawingCanvasWindowConfig { fit_scope: "selection".into(), ..Default::default() };
     for row in law["cases"].as_array().unwrap() {
         let selection: Vec<String> = serde_json::from_value(row["selection"].clone()).unwrap();
         let expected: [f64; 4] = serde_json::from_value(row["frame"].clone()).unwrap();
         let output = project_scene(Some(&scene), 7, &document, &config, &DrawingGesturePreview::default(), "selectDirect", &selection, &[], &[], &semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN, None).unwrap();
         let overlay = output.overlay_layers_json.as_deref().unwrap();
         assert_eq!(overlay.contains("overlay:selection-bounds"), !row["handles"].is_null());
         assert_eq!(output.framing.unwrap().bounds, expected);
     }
 }

 use semio_s_artifact_draw_drawing_scene_mounted::{LaneSegment,MountedFrame};
 #[test]
 fn editor_projects_the_captured_frame_for_a_newer_snapshot(){let document=DrawingSnapshot{artboard:Some(DrawingArtboard{width:800.0,height:900.0}),..Default::default()};let frame=MountedFrame{dimensions:[100.0,120.0],bounds:[-2.0,-3.0,110.0,130.0]};let scene=project_scene(None,7,&document,&config::DrawingCanvasWindowConfig::default(),&DrawingGesturePreview::default(),"selectDirect",&[],&[],&[],&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN,Some(frame)).unwrap();let records:Vec<serde_json::Value>=serde_json::from_str(&scene.folded_layers_json()).unwrap();assert_eq!(records.iter().find(|row|row["id"]=="artboard:dimensions").unwrap()["text"]["content"],"100 × 120");assert_eq!(scene.framing.unwrap().bounds,frame.bounds);}
 #[test]
 fn editor_keeps_outline_in_its_own_scene_lane(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("\u{1f333}\u{FE0F}outline/\u{1f9ea}\u{FE0F}tests/\u{1f9eb}\u{FE0F}fixtures/\u{1f523}\u{FE0F}.json")).unwrap();
  let mut document=DrawingSnapshot::default();
  for spec in fixture["layers"].as_array().unwrap(){
   let identity=semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(spec["id"].as_str().unwrap().to_string().into()).unwrap();
   let mut layer=semio_s_artifact_draw_drawing_model::create_layer_by_kind(identity,spec["kind"].as_str().unwrap());
   let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
   base.name=spec["name"].as_str().unwrap().into();base.locked=spec["locked"].as_bool().unwrap();base.visible=spec["visible"].as_bool().unwrap();
   document.layers.push(layer);
  }
  let selection=fixture["selection"].as_array().unwrap().iter().map(|value|value.as_str().unwrap().to_string()).collect::<Vec<_>>();
  for (locale,labels) in [("en",&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN),("de",&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_DE)]{
   for shared in [false,true]{
    let mut picture=window_picture::WindowPicture::default();
    let config=config::DrawingCanvasWindowConfig::default();let preview=DrawingGesturePreview::default();
    let first=project(None,7,&document,&config,&preview,"selectDirect",&selection,&[],&[],labels,None,&mut picture,shared,None).unwrap();
    let first_manifest=picture.manifest.inline();
    let outline:serde_json::Value=serde_json::from_str(first.selection_outline_json.as_deref().unwrap()).unwrap();
    assert_eq!(outline["rows"],fixture["expected"][locale]["rows"]);assert_eq!(outline["summary"],fixture["expected"][locale]["summary"]);
    let records:Vec<serde_json::Value>=serde_json::from_str(&first.folded_layers_json()).unwrap();
    assert!(records.iter().all(|record|record.get("outline").is_none()));
    let manifest_records:Vec<serde_json::Value>=serde_json::from_str(&first_manifest).unwrap();
    assert!(manifest_records.iter().all(|record|record.get("outline").is_none()));
    let second=project(None,7,&document,&config,&preview,"selectDirect",&selection,&[],&["kept-option".to_string()],labels,None,&mut picture,shared,None).unwrap();
    assert_ne!(first.selection_outline_json,second.selection_outline_json);
    assert_eq!(first.folded_layers_json(),second.folded_layers_json());
    assert_eq!(first_manifest,picture.manifest.inline());
   }
  }
 }
 #[test]
 fn editor_rejects_unpaired_raster_publication(){let document=DrawingSnapshot::default();let config=config::DrawingCanvasWindowConfig::default();let preview=DrawingGesturePreview::default();let view=semio_plugin::ViewModel::new(semio_plugin::Locale::En,semio_plugin::Terminology::Native);let empty=semio_framework_value::paged::PagedBytes::<{usize::MAX}>::default();let frame=MountedFrame{dimensions:[1.0,1.0],bounds:[0.0,0.0,1.0,1.0]};let lane=||(&empty,0,&[] as &[LaneSegment]);let node=render::<LaneSegment>(None,0,&document,&config,&preview,"selectDirect",&[],&[],&[],None,None,&view,None).unwrap();semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();assert!(render(None,0,&document,&config,&preview,"selectDirect",&[],&[],&[],Some(lane()),Some((frame.dimensions,frame.bounds)),&view,None).is_err());assert!(render::<LaneSegment>(None,0,&document,&config,&preview,"selectDirect",&[],&[],&[],None,Some((frame.dimensions,frame.bounds)),&view,None).is_err());}
}

#[cfg(test)]
#[path = "🧪️tests/✍️draft/🦀️.rs"]
mod draft_tests;

#[cfg(test)]
#[path = "🧪️tests/crop-overlay.rs"]
mod crop_overlay_tests;
