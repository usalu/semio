use crate::remove_characteristic_basis::RemoveCharacteristicBasis;
use crate::insert_characteristic_basis::InsertCharacteristicBasis;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveCharacteristicBasis, base: &En1997Snapshot) -> Option<crate::insert_characteristic_basis::InsertCharacteristicBasis> {
    (|| {
    match base.characteristic_bases.get(payload.index).cloned() {
        Some(characteristic_basis) => Some(InsertCharacteristicBasis { index: payload.index, characteristic_basis }),
        None => None,
    }

    })()
}
