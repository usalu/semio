use crate::remove_pile::RemovePile;
use crate::insert_pile::InsertPile;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemovePile, base: &En1997Snapshot) -> Option<crate::insert_pile::InsertPile> {
    (|| {
    let pile = base.piles.get(payload.index).cloned().unwrap_or_else(|| base.piles[0].clone());
    Some(InsertPile { index: payload.index, pile })

    })()
}
