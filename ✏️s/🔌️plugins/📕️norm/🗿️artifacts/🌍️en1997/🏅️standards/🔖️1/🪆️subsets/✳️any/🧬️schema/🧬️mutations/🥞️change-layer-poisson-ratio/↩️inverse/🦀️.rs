//! ↩️ `change-layer-poisson-ratio` inverse: restores the previous `poisson_ratio`.

use crate::change_layer_poisson_ratio::ChangeLayerPoissonRatio;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLayerPoissonRatio, base: &En1997Snapshot) -> Option<crate::change_layer_poisson_ratio::ChangeLayerPoissonRatio> {
    match base.layers.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeLayerPoissonRatio { id: payload.id.clone(), new_poisson_ratio: row.poisson_ratio }),
        None => None,
    }
}
