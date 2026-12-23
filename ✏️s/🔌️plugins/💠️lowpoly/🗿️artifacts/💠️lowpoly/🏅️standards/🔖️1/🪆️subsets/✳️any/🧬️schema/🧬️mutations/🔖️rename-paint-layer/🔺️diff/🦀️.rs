//! 🔺️ `rename-paint-layer` — sparse diff construction: one-field paint-layer patch on `name`. Warning
//! `no-op` when the object or layer index is absent, Warning `no-op` when the new name
//! equals the old (paint-layer `name` is a non-unique display string, not a key, so no
//! `duplicate-id` case applies here).

use super::RenamePaintLayer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_patch_paint_layer;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyPaintLayerPatch;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Diff
pub fn diff(payload: &RenamePaintLayer, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Object \"{}\" does not exist.", payload.object_id));
    };
    let Some(index) = object.layer_position(payload.index, payload.layer_id.as_deref()) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Paint layer {} does not exist on object \"{}\".", payload.index, payload.object_id));
    };
    let layer = &object.paint_layers[index];
    if layer.name == payload.new_name {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Paint layer {} is already named \"{}\".", payload.index, payload.new_name));
    }
    protocol::MutationOutcome::new(diff_patch_paint_layer(payload.object_id.clone(), index, LowpolyPaintLayerPatch { name: Some(payload.new_name.clone()), ..LowpolyPaintLayerPatch::default() }))
}
//#endregion 🔖️Diff
