//! 🔺️ `reorder-paint-layer` — one `move` paint edit. Warning `no-op` for an absent object or a position outside the
//! layer list, warning `no-op` when the layer already sits there.

use super::ReorderPaintLayer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_move_paint_layer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &ReorderPaintLayer, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Object \"{}\" does not exist.", payload.object_id));
    };
    let Some(index) = object.layer_position(payload.index, payload.layer_id.as_deref()) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Paint layer {} does not exist on object \"{}\".", payload.index, payload.object_id));
    };
    let new_index = payload.new_index.min(object.paint_layers.len() - 1);
    if index == new_index {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Paint layer {index} is already there."));
    }
    protocol::MutationOutcome::new(diff_move_paint_layer(payload.object_id.clone(), index, new_index))
}
//#endregion 🔖️Diff
