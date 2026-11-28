//! 🗂️ 🗂️ Drawing play app commands command — `move-layer`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::find_drawing_layer_location;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

//#region 🔖️DocumentHelpers
pub fn resolve_reorder_target(document: &DrawingSnapshot, target_id: &str, drop_position: &str) -> Result<(Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>, usize), Fault> {
    if !matches!(drop_position, "before" | "after" | "inside") { return Err(Fault::from("Unknown layer drop position")); }
    let target_id = target_id.rsplit(semio_plugin::TREE_WINDOW_PATH_SEPARATOR).next().unwrap_or(target_id);
    if target_id == "drawing-play-layers" || target_id == "drawing-play-layers.empty" { return Ok((None, document.layers.len())); }
    let selected = semio_s_artifact_draw_drawing_model::selected_drawing_layers(document, &[target_id.into()]);
    let layer = selected.first().ok_or_else(|| Fault::from("Drop target no longer exists"))?;
    let id = semio_s_artifact_draw_drawing_model::layer_id(layer);
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, id) { return Err(Fault::from("Unlock the destination before moving layers")); }
    if drop_position == "inside" {
        return match layer { semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group) => Ok((Some(group.base.id.clone()), group.children.len())), _ => Err(Fault::from("Only groups can contain layers")) };
    }
    let location = find_drawing_layer_location(document, id).ok_or_else(|| Fault::from("Drop target no longer exists"))?;
    Ok((location.parent_id, location.index + usize::from(drop_position == "after")))
}
//#endregion 🔖️DocumentHelpers

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "move-layer")]
pub struct MoveLayer {
    pub layer_id: String,
    pub target_id: String,
    pub drop_position: String,
}

pub fn plan(document: &DrawingSnapshot, payload: &MoveLayer) -> Result<DrawingMutation, Fault> {

    let source = find_drawing_layer_location(document, &payload.layer_id).ok_or_else(|| Fault::from("Layer no longer exists"))?;
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &payload.layer_id) { return Err(Fault::from("Unlock the layer before moving it")); }
    let (parent_id, mut index) = resolve_reorder_target(document, &payload.target_id, &payload.drop_position)?;
    let mut ancestor = parent_id.clone();
    while let Some(id) = ancestor {
        if id.eq_str(&payload.layer_id) { return Err(Fault::from("A group cannot contain itself")); }
        ancestor = find_drawing_layer_location(document, &id).and_then(|location| location.parent_id);
    }
    if source.parent_id == parent_id && source.index < index { index -= 1; }
    Ok(semio_s_artifact_draw_drawing_structure::reorder_layer::mutation::reorder_layer(payload.layer_id.clone().into(), parent_id, index))
}

pub fn handle(payload: &MoveLayer, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::mutations(vec![plan(doc.snapshot, payload)?]))
}

