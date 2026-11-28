use crate::change_pile_length::ChangePileLength;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &ChangePileLength, base: &En1997Snapshot) -> Option<crate::change_pile_length::ChangePileLength> {
    (|| {
    let length = base.piles.iter().find(|f| f.id == payload.id).map(|f| f.length).unwrap_or(payload.new_length);
    Some(ChangePileLength { id: payload.id.clone(), new_length: length })

    })()
}
