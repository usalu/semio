//! 🔺️ `create-layer` sparse diff — a tree-aware insertion, never a whole-snapshot capture.

use semio_s_artifact_raster_raster_diff::{diff_add_layer, RasterDiff};
use semio_s_artifact_raster_raster_model::{find_layer, layer_node_id};
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &crate::create_layer::mutation::CreateLayer, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    let new_id = layer_node_id(&payload.layer);
    if find_layer(&base.layers, new_id).is_some() {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A layer with id \"{}\" already exists.", new_id), [new_id.to_string()]);
    }
    let siblings = match payload.parent_id.as_deref() {
        None => base.layers.len(),
        Some(parent_id) => match find_layer(&base.layers, parent_id) {
            Some(RasterLayerNode::Group { children, .. }) => children.len(),
            Some(_) => return protocol::MutationOutcome::fatal("mutation.invariant", format!("Parent layer \"{}\" is not a group.", parent_id), [parent_id.to_string()]),
            None => return protocol::MutationOutcome::new(diff_add_layer(None, base.layers.len(), (*payload.layer).clone())).absorb_messages([protocol::MutationMessage::warning("mutation.precondition-drifted", format!("Parent group \"{}\" no longer exists; the layer was added at the top.", parent_id)).at([parent_id.to_string()])]),
        },
    };
    protocol::MutationOutcome::new(diff_add_layer(payload.parent_id.clone(), payload.index.min(siblings), (*payload.layer).clone()))
}
//#endregion 🔖️Diff
