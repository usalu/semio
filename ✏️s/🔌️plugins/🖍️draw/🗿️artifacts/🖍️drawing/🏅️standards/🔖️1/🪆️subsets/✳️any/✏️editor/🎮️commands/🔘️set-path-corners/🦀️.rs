//! 🔘️ Drawing command `set-path-corners`: the radius of one corner of a path, or of all its corners.
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_geometry::corner_rounding::{corner_vertices, Corner};
use semio_s_artifact_draw_drawing_geometry::drawing_placed_layers;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-path-corners")]
pub struct SetPathCorners {
    pub layer_id: String,
    pub index: Option<usize>,
    pub radius: f64,
}

/// 🧮️ The new list, or `None` when nothing changes; radius zero removes, no `index` means every corner.
pub fn plan_path_corners(segments: &[PathSegment], current: &[Corner], index: Option<usize>, radius: f64) -> Result<Option<Vec<Corner>>, &'static str> {
    if !(radius.is_finite() && radius >= 0.0) { return Err("drawing.input.radius"); }
    let roundable = corner_vertices(segments);
    let mut next: BTreeMap<usize, f64> = current.iter().map(|corner| (corner.index, corner.radius)).collect();
    let targets = match index {
        Some(index) if roundable.contains(&index) || next.contains_key(&index) => vec![index],
        Some(_) => return Err("drawing.path.corner-missing"),
        None => roundable,
    };
    for target in targets {
        if radius == 0.0 { next.remove(&target); } else { next.insert(target, radius); }
    }
    let next: Vec<Corner> = next.into_iter().map(|(index, radius)| Corner { index, radius }).collect();
    Ok((next != current).then_some(next))
}

pub fn handle(payload: &SetPathCorners, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let placed = drawing_placed_layers(doc.snapshot, &[payload.layer_id.as_str()]);
    let Some(entry) = placed.first() else { return Err(Fault::from("drawing.path.select-a-path-to-edit")); };
    if !entry.editable { return Err(Fault::from("drawing.path.locked")); }
    let DrawingLayerNode::Path(path) = entry.layer else { return Err(Fault::from("drawing.path.select-a-path-to-edit")); };
    let segments: Vec<PathSegment> = path.segments.iter().cloned().collect();
    let current: Vec<Corner> = path.corners.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
    let Some(next) = plan_path_corners(&segments, &current, payload.index, payload.radius).map_err(Fault::from)? else { return Ok(Emit::default()) };
    let corners = (!next.is_empty()).then(|| next.into_iter().collect());
    Ok(Emit::mutations(vec![semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), path.segments.clone(), corners)]))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
