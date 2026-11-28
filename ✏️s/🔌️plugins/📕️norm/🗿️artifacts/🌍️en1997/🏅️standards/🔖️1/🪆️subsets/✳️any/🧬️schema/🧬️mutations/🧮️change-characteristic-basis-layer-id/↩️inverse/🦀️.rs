//! ↩️ `change-characteristic-basis-layer-id` inverse: restores the previous `layer_id`.

use crate::change_characteristic_basis_layer_id::ChangeCharacteristicBasisLayerId;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeCharacteristicBasisLayerId, base: &En1997Snapshot) -> Option<crate::change_characteristic_basis_layer_id::ChangeCharacteristicBasisLayerId> {
    match base.characteristic_bases.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeCharacteristicBasisLayerId { id: payload.id.clone(), new_layer_id: row.layer_id.clone() }),
        None => None,
    }
}
