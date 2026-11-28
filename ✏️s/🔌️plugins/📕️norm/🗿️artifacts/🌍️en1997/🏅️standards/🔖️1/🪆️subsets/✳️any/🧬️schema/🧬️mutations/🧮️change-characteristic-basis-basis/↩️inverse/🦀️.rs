//! ↩️ `change-characteristic-basis-basis` inverse: restores the previous `basis`.

use crate::change_characteristic_basis_basis::ChangeCharacteristicBasisBasis;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeCharacteristicBasisBasis, base: &En1997Snapshot) -> Option<crate::change_characteristic_basis_basis::ChangeCharacteristicBasisBasis> {
    match base.characteristic_bases.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeCharacteristicBasisBasis { id: payload.id.clone(), new_basis: row.basis }),
        None => None,
    }
}
