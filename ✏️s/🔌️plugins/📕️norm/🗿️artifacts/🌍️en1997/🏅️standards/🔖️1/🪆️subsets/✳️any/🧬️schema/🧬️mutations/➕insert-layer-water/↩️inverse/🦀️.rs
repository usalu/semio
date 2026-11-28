use crate::insert_layer_water::InsertLayerWater;
use crate::remove_layer_water::RemoveLayerWater;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertLayerWater, base: &En1997Snapshot) -> Option<crate::remove_layer_water::RemoveLayerWater> {
    (|| {
    let at = payload.index.min(base.layer_waters.len());
    Some(RemoveLayerWater { index: at })

    })()
}
