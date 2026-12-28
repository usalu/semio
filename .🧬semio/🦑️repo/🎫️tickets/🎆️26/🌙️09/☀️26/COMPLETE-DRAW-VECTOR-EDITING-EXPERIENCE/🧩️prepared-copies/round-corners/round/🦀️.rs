//! 🔘️ Rounds the chosen corners of paths and shapes into plain geometry, one layer per step, for the edit and its preview.

use super::*;
use semio_s_artifact_draw_drawing_editor_interaction::points::parse_point_id;
use semio_s_artifact_draw_drawing_geometry::corner_rounding::corner_vertices;
use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;

/// 📏️ The radius a preview starts with, in drawing units.
pub(super) const DEFAULT_RADIUS: f64 = 10.0;

/// 🎯️ One job per shown, unlocked path or shape among `selected` that has a corner to round: its selected anchor nodes, or all its corners.
pub(super) fn gather(document: &DrawingSnapshot, selected: &[String], radius: f64, points: &[String]) -> Result<Vec<(String, Step)>, Fault> {
    if !radius.is_finite() || !(1e-6..=1e6).contains(&radius) { return Err(Fault::from("drawing.input.corner-radius")); }
    let anchors = points.iter().filter_map(|id| parse_point_id(id)).filter(|point| point.point == PathPoint::Anchor).collect::<Vec<_>>();
    let (mut targets, mut total) = (Vec::new(), 0);
    for layer in selected_drawing_layers(document, selected) {
        let id = layer_base(layer).id.to_string_owner();
        let Ok(source) = placed(document, &id) else { continue };
        if !matches!(source.layer, DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_)) { continue; }
        let segments = layer_to_path_segments(source.layer);
        total += segments.len();
        if targets.len() >= MAX_TARGETS || total > MAX_SEGMENTS { return Err(Fault::from("drawing.selection.the-selected-geometry-is-too-large")); }
        let picked = anchors.iter().filter(|point| point.layer_id == id).map(|point| point.index).collect::<BTreeSet<_>>();
        let corners = corner_vertices(&segments).into_iter().filter(|vertex| picked.is_empty() || picked.contains(vertex)).collect::<Vec<_>>();
        if corners.is_empty() { continue; }
        targets.push((id, Step::Simplify(super::simplify::Simplify::rounding(segments, corners, radius / scale_of(source.world), source.world))));
    }
    if targets.is_empty() { return Err(Fault::from("drawing.path.no-corner-to-round")); }
    Ok(targets)
}

/// 🧾️ Writes each rounded layer back in place; `true` when a shape became a path.
pub(super) fn publish(document: &DrawingSnapshot, ids: &[String], results: &[Vec<PathSegment>]) -> Result<(Vec<DrawingMutation>, bool), Fault> {
    let mut order = Order { document, siblings: BTreeMap::new() };
    let (mut mutations, mut converted) = (Vec::new(), false);
    for (id, segments) in ids.iter().zip(results) {
        let source = placed(document, id)?;
        converted |= matches!(source.layer, DrawingLayerNode::Shape(_));
        let index = order.remove(&source.parent_id, id, &mut mutations);
        order.insert(&source.parent_id, index, path_layer(layer_base(source.layer).clone(), segments.clone()), &mut mutations);
    }
    Ok((mutations, converted))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
