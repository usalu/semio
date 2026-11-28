//! ↩️ `change-layer-cohesion-undrained` inverse: restores the previous `cohesion_undrained`.

use crate::change_layer_cohesion_undrained::ChangeLayerCohesionUndrained;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLayerCohesionUndrained, base: &En1997Snapshot) -> Option<crate::change_layer_cohesion_undrained::ChangeLayerCohesionUndrained> {
    match base.layers.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeLayerCohesionUndrained { id: payload.id.clone(), new_cohesion_undrained: row.cohesion_undrained }),
        None => None,
    }
}
