//! ⚓️ Aligning and distributing the selected anchors of the selected paths, their handles with them, as one edit.
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_editor_interaction::points;
use semio_s_artifact_draw_drawing_editor_tool::{drawing_point_targets, layer_world_matrix, placed_point};
use semio_s_artifact_draw_drawing_geometry::anchor_alignment::{anchor_moves, Axes, Target};
use semio_s_artifact_draw_drawing_geometry::editing::{translate_world_path_points, PathPoint, PathPointRef};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, DrawingLayerNode, PathSegment};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use std::collections::BTreeMap;

/// 🎛️ The `editSelection` operations this module plans.
pub const OPERATIONS: [(&str, Axes, Target); 9] = [
    ("alignAnchorsLeft", Axes::X, Target::Lowest),
    ("alignAnchorsRight", Axes::X, Target::Highest),
    ("alignAnchorsTop", Axes::Y, Target::Lowest),
    ("alignAnchorsBottom", Axes::Y, Target::Highest),
    ("averageAnchorsX", Axes::X, Target::Average),
    ("averageAnchorsY", Axes::Y, Target::Average),
    ("averageAnchorsBoth", Axes::Both, Target::Average),
    ("distributeAnchorsHorizontal", Axes::X, Target::Spread),
    ("distributeAnchorsVertical", Axes::Y, Target::Spread),
];

pub fn arrangement(operation: &str) -> Option<(Axes, Target)> {
    OPERATIONS.iter().find(|(name, ..)| *name == operation).map(|(_, axes, target)| (*axes, *target))
}

/// ⚓️ The edit that moves the selected anchors, and the point selection bound to the new geometry.
pub fn plan(document: &DrawingSnapshot, ids: &[String], point_ids: &[String], axes: Axes, target: Target) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let missing = || Fault::from("drawing.path.select-path-points-to-move");
    let anchors = drawing_point_targets(document, ids, point_ids)?.into_iter().filter(|target| target.point == PathPoint::Anchor).collect::<Vec<_>>();
    if anchors.len() < 2 { return Err(missing()); }
    let mut placed = Vec::with_capacity(anchors.len());
    for anchor in &anchors {
        let id = anchor.layer_id.to_string_owner();
        let Some(DrawingLayerNode::Path(path)) = find_drawing_layer(document, &id) else { return Err(missing()) };
        let to = match path.segments.get(anchor.index) {
            Some(PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. }) => *to,
            _ => return Err(missing()),
        };
        placed.push(placed_point(layer_world_matrix(document, &id), to));
    }
    let mut edited = BTreeMap::<String, Vec<PathSegment>>::new();
    for (anchor, delta) in anchors.iter().zip(anchor_moves(&placed, axes, target)) {
        if delta == [0.0, 0.0] { continue; }
        let id = anchor.layer_id.to_string_owner();
        let Some(DrawingLayerNode::Path(path)) = find_drawing_layer(document, &id) else { return Err(missing()) };
        let source = edited.remove(&id).unwrap_or_else(|| path.segments.iter().cloned().collect());
        let next = translate_world_path_points(&source, &[PathPointRef { index: anchor.index, point: PathPoint::Anchor }], layer_world_matrix(document, &id), delta).map_err(Fault::from)?;
        edited.insert(id, next);
    }
    let mut selected = point_ids.to_vec();
    let mut mutations = Vec::new();
    for (id, segments) in edited {
        let Some(DrawingLayerNode::Path(path)) = find_drawing_layer(document, &id) else { return Err(missing()) };
        let (old, new) = points::geometry_id(&path.segments).zip(points::geometry_id(&segments)).ok_or_else(|| Fault::from("drawing.path.invalid-path-geometry"))?;
        for point in &mut selected {
            let next = points::parse_point_id(point).filter(|point| point.layer_id == id && point.geometry == old).and_then(|point| points::point_id(&id, &new, point.index, point.point));
            if let Some(next) = next { *point = next; }
        }
        mutations.push(semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), segments.into()));
    }
    Ok((mutations, selected))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
