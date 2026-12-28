//! 🎚️ Drawing command `edit-width-profile`: add, move, resize, remove or reset the width stops of a stroke.
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_geometry::drawing_placed_layers;
use semio_s_artifact_draw_drawing_geometry::width_profile::{add_width_stop, move_width_stop, remove_width_stop, resize_width_stop, WidthStop};
use semio_s_artifact_draw_drawing_model::layer_base;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit-width-profile")]
pub struct EditWidthProfile {
    pub layer_id: String,
    pub kind: String,
    pub index: Option<usize>,
    pub at: Option<f64>,
    pub left: Option<f64>,
    pub right: Option<f64>,
}

/// ➗️ The middle of the widest gap between the ends and the stops.
pub fn widest_gap(stops: &[WidthStop]) -> f64 {
    if stops.is_empty() { return 0.5; }
    let marks: Vec<f64> = std::iter::once(0.0).chain(stops.iter().map(|stop| stop.at)).chain(std::iter::once(1.0)).collect();
    marks.windows(2).fold((0.0, 0.5), |(widest, middle), pair| if pair[1] - pair[0] > widest { (pair[1] - pair[0], (pair[0] + pair[1]) / 2.0) } else { (widest, middle) }).1
}

/// 🧮️ The stops after one edit; an empty answer means the stroke loses its profile.
pub fn plan_width_edit(stops: &[WidthStop], kind: &str, index: Option<usize>, at: Option<f64>, left: Option<f64>, right: Option<f64>) -> Result<Vec<WidthStop>, &'static str> {
    if [at, left, right].into_iter().flatten().any(|value| !value.is_finite()) { return Err("drawing.input.width-profile"); }
    let held = || index.filter(|&index| index < stops.len()).ok_or("drawing.stroke.width-stop-missing");
    match kind {
        "add" => add_width_stop(stops, at.unwrap_or_else(|| widest_gap(stops))).map(|(stops, _)| stops).ok_or("drawing.document.width-profiles-hold-1-to-64-stops"),
        "move" => Ok(move_width_stop(stops, held()?, at.ok_or("drawing.input.width-profile")?)),
        "resize" => { let index = held()?; Ok(resize_width_stop(stops, index, left.unwrap_or(stops[index].left), right.unwrap_or(stops[index].right))) }
        "remove" => Ok(remove_width_stop(stops, held()?)),
        "reset" => Ok(Vec::new()),
        _ => Err("drawing.input.width-profile"),
    }
}

pub fn handle(payload: &EditWidthProfile, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let placed = drawing_placed_layers(doc.snapshot, &[payload.layer_id.as_str()]);
    let Some(entry) = placed.first() else { return Err(Fault::from("drawing.stroke.width-profile-needs-a-stroke")); };
    if !entry.editable { return Err(Fault::from("drawing.path.locked")); }
    let base = layer_base(entry.layer);
    let Some(stroke) = base.attributes.stroke.as_ref() else { return Err(Fault::from("drawing.stroke.width-profile-needs-a-stroke")); };
    let current: Vec<WidthStop> = stroke.width_profile.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
    let next = plan_width_edit(&current, &payload.kind, payload.index, payload.at, payload.left, payload.right).map_err(Fault::from)?;
    if next == current { return Ok(Emit::default()); }
    let mut stroke = stroke.clone();
    stroke.width_profile = (!next.is_empty()).then(|| next.into_iter().collect());
    Ok(Emit::mutations(vec![semio_s_artifact_draw_drawing_style::replace_layer_stroke::mutation::replace_layer_stroke(base.id.clone(), Some(stroke))]))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
