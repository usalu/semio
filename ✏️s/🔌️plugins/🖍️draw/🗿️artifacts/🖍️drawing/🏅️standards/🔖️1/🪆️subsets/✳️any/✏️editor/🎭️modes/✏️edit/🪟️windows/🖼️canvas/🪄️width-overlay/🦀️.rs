//! 🪄️ The width tool over the canvas: per stop the dot on the path and its two tips, and the outline a running drag
//! would paint. Points are placed through the layer's world matrix, sizes in screen pixels. Needs
//! `StrokeStyle.width_profile`.
use super::*;
use crate::width_tool::{Contour, WidthPreparation};
use semio_s_artifact_draw_drawing_geometry::width_profile::{profile_outline, width_handles, ProfileStyle, WidthStop};
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base};

const OVERLAY_SEGMENT_LIMIT: usize = 4096;

fn contours_of(segments: &[PathSegment], tolerance: f64) -> Vec<Contour> {
    let mut preparation = WidthPreparation::new(segments, tolerance);
    while !preparation.advance() {}
    preparation.finish()
}

fn square(center: [f64; 2], radius: f64) -> Vec<PathSegment> {
    let [x, y] = center;
    vec![PathSegment::Move { to: [x - radius, y - radius] }, PathSegment::Line { to: [x + radius, y - radius] }, PathSegment::Line { to: [x + radius, y + radius] }, PathSegment::Line { to: [x - radius, y + radius] }, PathSegment::Close]
}

/// 🎨️ The overlay records of the single selected, unlocked and visible stroke.
pub(super) fn width_overlay_records(document: &DrawingSnapshot, preview: &DrawingGesturePreview, nodes: &[semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode<'_>], selection: &[String], zoom: f64) -> Vec<DslValue> {
    let [layer_id] = selection else { return Vec::new() };
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, layer_id) { return Vec::new(); }
    let Some(layer) = find_drawing_layer(document, layer_id) else { return Vec::new() };
    let Some(stroke) = layer_base(layer).attributes.stroke.as_ref() else { return Vec::new() };
    let Some(node) = nodes.iter().find(|node| node.id == layer_id.as_str() && node.visible) else { return Vec::new() };
    let segments = semio_s_artifact_draw_drawing_geometry::layer_to_path_segments(layer);
    if segments.len() > OVERLAY_SEGMENT_LIMIT { return Vec::new(); }
    let dragged = preview.width.as_ref().filter(|(held, _)| held == layer_id).map(|(_, stops)| stops.clone());
    let stops: Vec<WidthStop> = dragged.clone().unwrap_or_else(|| stroke.width_profile.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default());
    let m = node.transform;
    let scale = (m[0] * m[3] - m[1] * m[2]).abs().sqrt().max(1e-9);
    let pixel = 1.0 / (zoom * scale);
    let world = |p: [f64; 2]| [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut records = Vec::new();
    for (contour_index, contour) in contours_of(&segments, 0.25 * pixel).iter().enumerate() {
        if dragged.is_some() {
            let dash: Vec<f64> = stroke.dash.as_ref().map(|dash| dash.iter().copied().collect()).unwrap_or_default();
            let style = ProfileStyle { width: stroke.width, cap: stroke.cap, join: stroke.join, miter_limit: stroke.miter_limit_or_default(), dash: &dash, dash_offset: stroke.dash_offset.unwrap_or(0.0) };
            for (ring_index, ring) in profile_outline(&contour.points, contour.closed, &stops, &style, 0.25 * pixel).unwrap_or_default().into_iter().enumerate() {
                let outline: Vec<PathSegment> = ring.into_iter().enumerate().map(|(at, p)| if at == 0 { PathSegment::Move { to: world(p) } } else { PathSegment::Line { to: world(p) } }).chain([PathSegment::Close]).collect();
                records.push(overlay_record(&format!("overlay:width:{contour_index}:outline:{ring_index}"), identity, &outline, None, DRAWING_OVERLAY_MARQUEE_STROKE, 1.0 / zoom));
            }
        }
        for (index, [dot, left, right]) in width_handles(&contour.points, contour.closed, stroke.width, &stops).into_iter().enumerate() {
            let (dot, left, right) = (world(dot), world(left), world(right));
            let bar = vec![PathSegment::Move { to: left }, PathSegment::Line { to: right }];
            records.push(overlay_record(&format!("overlay:width:{contour_index}:{index}:bar"), identity, &bar, None, DRAWING_OVERLAY_SELECTION_STROKE, 1.0 / zoom));
            for (name, point) in [("left", left), ("right", right)] {
                records.push(overlay_record(&format!("overlay:width:{contour_index}:{index}:{name}"), identity, &square(point, 4.0 / zoom), Some([1.0; 4]), DRAWING_OVERLAY_SELECTION_STROKE, 1.0 / zoom));
            }
            records.push(overlay_record(&format!("overlay:width:{contour_index}:{index}:dot"), identity, &square(dot, 3.0 / zoom), Some(DRAWING_OVERLAY_SELECTION_STROKE), DRAWING_OVERLAY_SELECTION_STROKE, 1.0 / zoom));
        }
    }
    records
}
