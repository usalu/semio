use crate::remove_layer::RemoveLayer;
use crate::insert_layer::InsertLayer;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveLayer, base: &En1997Snapshot) -> Option<crate::insert_layer::InsertLayer> {
    (|| {
    let layer = base.layers.get(payload.index).cloned().unwrap_or_else(|| base.layers[0].clone());
    Some(InsertLayer { index: payload.index, layer })

    })()
}
