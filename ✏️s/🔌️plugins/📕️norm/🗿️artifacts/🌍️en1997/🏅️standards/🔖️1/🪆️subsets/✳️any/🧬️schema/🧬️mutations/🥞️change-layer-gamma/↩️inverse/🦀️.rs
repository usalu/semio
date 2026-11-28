//! ↩️ `change-layer-gamma` inverse: restores the previous `gamma`.

use crate::change_layer_gamma::ChangeLayerGamma;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLayerGamma, base: &En1997Snapshot) -> Option<crate::change_layer_gamma::ChangeLayerGamma> {
    match base.layers.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeLayerGamma { id: payload.id.clone(), new_gamma: row.gamma }),
        None => None,
    }
}
