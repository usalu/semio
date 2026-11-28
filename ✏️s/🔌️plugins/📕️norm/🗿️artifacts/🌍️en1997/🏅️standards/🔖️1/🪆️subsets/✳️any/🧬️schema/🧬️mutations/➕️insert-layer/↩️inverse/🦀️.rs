use crate::insert_layer::InsertLayer;
use crate::remove_layer::RemoveLayer;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertLayer, base: &En1997Snapshot) -> Option<crate::remove_layer::RemoveLayer> {
    (|| {
    let at = payload.index.min(base.layers.len());
    Some(RemoveLayer { index: at })

    })()
}
