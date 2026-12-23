//! 🔺️ `remove-paint-layer` — sparse diff construction (delegates to the existing remove-paint-layer
//! field-delta constructor). Warning `no-op` when the owning object or the layer index is
//! absent.

use super::RemovePaintLayer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_remove_paint_layer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &RemovePaintLayer, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Object \"{}\" does not exist.", payload.object_id));
    };
    let Some(index) = object.layer_position(payload.index, payload.layer_id.as_deref()) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Paint layer {} does not exist on object \"{}\".", payload.index, payload.object_id));
    };
    protocol::MutationOutcome::new(diff_remove_paint_layer(payload.object_id.clone(), index))
}
//#endregion 🔖️Diff
