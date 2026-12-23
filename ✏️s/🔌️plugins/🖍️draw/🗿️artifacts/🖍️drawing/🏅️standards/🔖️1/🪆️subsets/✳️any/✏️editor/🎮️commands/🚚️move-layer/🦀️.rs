//! 🗂️ 🗂️ Drawing play app commands command — `move-layer`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::find_drawing_layer_location;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

//#region 🔖️DocumentHelpers
pub fn resolve_reorder_target(document: &DrawingSnapshot, target_id: &str, drop_position: &str) -> Result<(Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>, usize), Fault> {
    if !matches!(drop_position, "before" | "after" | "inside") { return Err(Fault::from("drawing.layer.drop-position")); }
    let target_id = target_id.rsplit(semio_plugin::TREE_WINDOW_PATH_SEPARATOR).next().unwrap_or(target_id);
    if target_id == "drawing-play-layers" || target_id == "drawing-play-layers.empty" { return Ok((None, document.layers.len())); }
    let selected = semio_s_artifact_draw_drawing_model::selected_drawing_layers(document, &[target_id.into()]);
    let layer = selected.first().ok_or_else(|| Fault::from("drawing.layer.drop-target-gone"))?;
    let id = semio_s_artifact_draw_drawing_model::layer_id(layer);
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, id) { return Err(Fault::from("drawing.layer.destination-locked")); }
    if drop_position == "inside" {
        return match layer { semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group) => Ok((Some(group.base.id.clone()), group.children.len())), _ => Err(Fault::from("drawing.layer.drop-requires-group")) };
    }
    let location = find_drawing_layer_location(document, id).ok_or_else(|| Fault::from("drawing.layer.drop-target-gone"))?;
    Ok((location.parent_id, location.index + usize::from(drop_position == "after")))
}
/// 📚️ The layers of `ids` in document order, without those inside another of them.
pub fn roots(document: &DrawingSnapshot, ids: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![document.layers.iter()];
    while let Some(layers) = stack.last_mut() {
        let Some(layer) = layers.next() else { stack.pop(); continue; };
        let base = semio_s_artifact_draw_drawing_model::layer_base(layer);
        if ids.iter().any(|id| base.id.eq_str(id)) { found.push(base.id.to_string_owner()); continue; }
        if let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group) = layer { stack.push(group.children.iter()); }
    }
    found
}

/// 🚚️ Moves the layers `ids` together to `target_id` at `drop_position`, keeping their order, as one edit.
pub fn plan_many(document: &DrawingSnapshot, ids: &[String], target_id: &str, drop_position: &str) -> Result<Vec<DrawingMutation>, Fault> {
    let moving = roots(document, ids);
    let mut working = document.clone();
    let mut mutations = Vec::new();
    let (mut target, mut position) = (target_id.to_string(), drop_position.to_string());
    if moving.iter().any(|id| id == &target) { return Err(Fault::from("drawing.layer.drop-cycle")); }
    for layer_id in moving {
        let mutation = plan(&working, &MoveLayer { layer_id: layer_id.clone(), target_id: target.clone(), drop_position: position.clone() })?;
        semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut working, &mutation).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
        mutations.push(mutation);
        (target, position) = (layer_id, "after".to_string());
    }
    Ok(mutations)
}

/// ⌨️ The keyboard twin of dragging in the layer tree: `inside` moves the layers into the group just above them in the
/// list (else just below), otherwise out of their group, right after it.
pub fn plan_nested(document: &DrawingSnapshot, ids: &[String], inside: bool) -> Result<Vec<DrawingMutation>, Fault> {
    let moving = roots(document, ids);
    let first = moving.first().ok_or_else(|| Fault::from("drawing.layer.move-selection"))?;
    let location = find_drawing_layer_location(document, first).ok_or_else(|| Fault::from("drawing.selection.layer-no-longer-exists"))?;
    let parent = location.parent_id.map(|id| id.to_string_owner());
    if !inside {
        let parent = parent.ok_or_else(|| Fault::from("drawing.layer.not-in-group"))?;
        return plan_many(document, &moving, &parent, "after");
    }
    let siblings = match parent.as_deref().and_then(|id| semio_s_artifact_draw_drawing_model::find_drawing_layer(document, id)) {
        Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group)) => &group.children,
        _ => &document.layers,
    };
    let group = |layer: &&semio_s_artifact_draw_drawing_model::DrawingLayerNode| matches!(layer, semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(_)) && !moving.iter().any(|id| semio_s_artifact_draw_drawing_model::layer_base(layer).id.eq_str(id));
    let target = siblings.iter().take(location.index).filter(group).last().or_else(|| siblings.iter().skip(location.index).find(group)).ok_or_else(|| Fault::from("drawing.layer.no-group-beside"))?;
    plan_many(document, &moving, &semio_s_artifact_draw_drawing_model::layer_base(target).id.to_string_owner(), "inside")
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

    let source = find_drawing_layer_location(document, &payload.layer_id).ok_or_else(|| Fault::from("drawing.selection.layer-no-longer-exists"))?;
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &payload.layer_id) { return Err(Fault::from("drawing.layer.unlock-the-layer-before-moving-it")); }
    let (parent_id, mut index) = resolve_reorder_target(document, &payload.target_id, &payload.drop_position)?;
    let mut ancestor = parent_id.clone();
    while let Some(id) = ancestor {
        if id.eq_str(&payload.layer_id) { return Err(Fault::from("drawing.layer.drop-cycle")); }
        ancestor = find_drawing_layer_location(document, &id).and_then(|location| location.parent_id);
    }
    if source.parent_id == parent_id && source.index < index { index -= 1; }
    Ok(semio_s_artifact_draw_drawing_structure::reorder_layer::mutation::reorder_layer(payload.layer_id.clone().into(), parent_id, index))
}

pub fn handle(payload: &MoveLayer, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::mutations(vec![plan(doc.snapshot, payload)?]))
}

