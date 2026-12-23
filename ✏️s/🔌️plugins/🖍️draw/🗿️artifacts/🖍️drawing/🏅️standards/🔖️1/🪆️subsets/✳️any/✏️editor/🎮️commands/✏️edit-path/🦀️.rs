//! ✏️ Undoable edits of the selected path's anchors and handles.
use semio_s_artifact_draw_drawing_editor_tool::{DrawingSession, point_selection_effect};
use semio_s_artifact_draw_drawing_editor_interaction::points;
use std::collections::BTreeMap;
use semio_s_artifact_draw_drawing_geometry::editing::{edit_path, NodeMode, PathEdit, PathPoint};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit-path")]
pub struct EditPath {
    pub layer_id: String,
    #[dsl(statements, block)]
    pub edit: Box<PathEdit>,
}

pub fn handle(payload: &EditPath, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    if let PathEdit::Nodes { indices, mode } = payload.edit.as_ref() {
        if indices.is_empty() { return selected_nodes(doc.snapshot, *mode, session); }
    }
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(doc.snapshot, &payload.layer_id) { return Err(Fault::from("drawing.path.locked")); }
    let Some(DrawingLayerNode::Path(path)) = semio_s_artifact_draw_drawing_model::find_drawing_layer(doc.snapshot, &payload.layer_id) else { return Err(Fault::from("drawing.path.select-a-path-to-edit")); };
    if let PathEdit::Cut { index, t } = *payload.edit {
        let admission = doc.operation()?;
        let (mutations, selection) = session.with_identity_control(|control| crate::edit_selection::paths::cut_parameter(doc.snapshot, &payload.layer_id, index, t, admission, control))?;
        let mut emit = Emit::mutations(mutations);
        emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::interaction_select_effect(&selection, "replace"));
        emit.effects.push(point_selection_effect(&[]));
        return Ok(emit);
    }
    let segments = edit_path(&path.segments, &payload.edit).map_err(Fault::from)?;
    if segments.iter().eq(path.segments.iter()) {return Ok(Emit::default());}
    let mut points = session.interaction.points.clone();
    let rebind = matches!(payload.edit.as_ref(), PathEdit::Node {..}|PathEdit::Nodes {..}|PathEdit::Position {..}|PathEdit::Coordinate {..}|PathEdit::Translate {..});
    rebind_points(&mut points, &payload.layer_id, &path.segments.iter().cloned().collect::<Vec<_>>(), &segments, rebind)?;
    let mut emit=Emit::mutations(vec![semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), segments.into())]);
    if !session.interaction.points.is_empty() {emit.effects.push(point_selection_effect(&points));}
    Ok(emit)
}

/// 📍️ Moves the selected points of an edited path onto its new geometry, or drops them.
fn rebind_points(selected: &mut Vec<String>, layer_id: &str, before: &[PathSegment], after: &[PathSegment], keep: bool) -> Result<(), Fault> {
    if selected.is_empty() { return Ok(()); }
    let geometry = |segments: &[PathSegment]| points::geometry_id(segments).ok_or_else(|| Fault::from("drawing.path.invalid-path-geometry"));
    let (old, new) = (geometry(before)?, geometry(after)?);
    let keep = keep && before.len() == after.len();
    *selected = selected.iter().filter_map(|id| {
        let Some(point) = points::parse_point_id(id) else { return None; };
        if point.layer_id != layer_id { return Some(id.clone()); }
        if !keep || point.geometry != old || !after.get(point.index).is_some_and(|segment| points::point_slots(segment).contains(&point.point)) { return None; }
        points::point_id(point.layer_id, &new, point.index, point.point)
    }).collect();
    Ok(())
}

/// 🪄️ Gives every selected anchor, on every path, one node mode as a single undoable edit.
fn selected_nodes(snapshot: &DrawingSnapshot, mode: NodeMode, session: &DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let mut anchors = BTreeMap::<String, Vec<usize>>::new();
    for id in &session.interaction.points {
        if let Some(point) = points::parse_point_id(id).filter(|point| point.point == PathPoint::Anchor) { anchors.entry(point.layer_id.to_owned()).or_default().push(point.index); }
    }
    if anchors.is_empty() { return Err(Fault::from("drawing.path.select-path-nodes")); }
    let mut selected = session.interaction.points.clone();
    let mut mutations = Vec::new();
    for (layer_id, indices) in anchors {
        if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(snapshot, &layer_id) { return Err(Fault::from("drawing.path.locked")); }
        let Some(DrawingLayerNode::Path(path)) = semio_s_artifact_draw_drawing_model::find_drawing_layer(snapshot, &layer_id) else { return Err(Fault::from("drawing.path.select-a-path-to-edit")); };
        let segments = edit_path(&path.segments, &PathEdit::Nodes { indices, mode }).map_err(Fault::from)?;
        if segments.iter().eq(path.segments.iter()) { continue; }
        rebind_points(&mut selected, &layer_id, &path.segments.iter().cloned().collect::<Vec<_>>(), &segments, true)?;
        mutations.push(semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), segments.into()));
    }
    if mutations.is_empty() { return Ok(Emit::default()); }
    let mut emit = Emit::mutations(mutations);
    emit.effects.push(point_selection_effect(&selected));
    Ok(emit)
}
