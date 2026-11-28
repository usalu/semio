//! ↩️ `change-layer-gamma-prime` inverse: restores the previous `gamma_prime`.

use crate::change_layer_gamma_prime::ChangeLayerGammaPrime;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLayerGammaPrime, base: &En1997Snapshot) -> Option<crate::change_layer_gamma_prime::ChangeLayerGammaPrime> {
    match base.layers.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeLayerGammaPrime { id: payload.id.clone(), new_gamma_prime: row.gamma_prime }),
        None => None,
    }
}
