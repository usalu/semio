use crate::insert_characteristic_basis::InsertCharacteristicBasis;
use crate::remove_characteristic_basis::RemoveCharacteristicBasis;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertCharacteristicBasis, base: &En1997Snapshot) -> Option<crate::remove_characteristic_basis::RemoveCharacteristicBasis> {
    (|| {
    let at = payload.index.min(base.characteristic_bases.len());
    Some(RemoveCharacteristicBasis { index: at })

    })()
}
