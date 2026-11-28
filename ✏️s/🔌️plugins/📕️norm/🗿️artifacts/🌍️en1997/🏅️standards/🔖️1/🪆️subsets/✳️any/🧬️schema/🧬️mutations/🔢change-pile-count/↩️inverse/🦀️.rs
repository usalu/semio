use crate::change_pile_count::ChangePileCount;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &ChangePileCount, base: &En1997Snapshot) -> Option<crate::change_pile_count::ChangePileCount> {
    (|| {
    let count = base.piles.iter().find(|f| f.id == payload.id).map(|f| f.count).unwrap_or(payload.new_count);
    Some(ChangePileCount { id: payload.id.clone(), new_count: count })

    })()
}
