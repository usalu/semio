//! 🔺️ `change-paint-layer-opacity` — sparse diff construction: one-field paint-layer patch. Warning
//! `no-op` when the object or layer index is absent, Warning `no-op` when unchanged.

use super::ChangePaintLayerOpacity;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_patch_paint_layer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyPaintLayerPatch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &ChangePaintLayerOpacity, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Object \"{}\" does not exist.", payload.object_id));
    };
    let Some(index) = object.layer_position(payload.index, payload.layer_id.as_deref()) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Paint layer {} does not exist on object \"{}\".", payload.index, payload.object_id));
    };
    let layer = &object.paint_layers[index];
    if layer.opacity == payload.new_opacity {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Paint layer {} opacity is already {}.", payload.index, payload.new_opacity));
    }
    protocol::MutationOutcome::new(diff_patch_paint_layer(payload.object_id.clone(), index, LowpolyPaintLayerPatch { opacity: Some(payload.new_opacity), ..LowpolyPaintLayerPatch::default() }))
}
//#endregion 🔖️Diff
