//! 🔺️ `duplicate-paint-layer` — one `insert` paint edit of the copied layer at `index + 1`. Warning `no-op` for an
//! absent object or layer.

use super::DuplicatePaintLayer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_add_paint_layer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyPaintLayer, LowpolySnapshot};

//#region 🔖️Diff
pub fn diff(payload: &DuplicatePaintLayer, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Object \"{}\" does not exist.", payload.object_id));
    };
    let Some(index) = object.layer_position(payload.index, payload.layer_id.as_deref()) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Paint layer {} does not exist on object \"{}\".", payload.index, payload.object_id));
    };
    let layer = &object.paint_layers[index];
    let copy = LowpolyPaintLayer { id: payload.new_id.clone().unwrap_or_else(|| object.new_layer_id("")), name: payload.new_name.clone(), ..layer.clone() };
    protocol::MutationOutcome::new(diff_add_paint_layer(payload.object_id.clone(), index + 1, copy))
}
//#endregion 🔖️Diff
