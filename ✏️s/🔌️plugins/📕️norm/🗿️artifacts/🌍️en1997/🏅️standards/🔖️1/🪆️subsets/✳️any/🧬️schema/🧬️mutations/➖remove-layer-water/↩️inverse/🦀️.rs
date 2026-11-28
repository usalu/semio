use crate::remove_layer_water::RemoveLayerWater;
use crate::insert_layer_water::InsertLayerWater;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveLayerWater, base: &En1997Snapshot) -> Option<crate::insert_layer_water::InsertLayerWater> {
    (|| {
    match base.layer_waters.get(payload.index).cloned() {
        Some(layer_water) => Some(InsertLayerWater { index: payload.index, layer_water }),
        None => None,
    }

    })()
}
