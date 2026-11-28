use crate::insert_pile::InsertPile;
use crate::remove_pile::RemovePile;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertPile, base: &En1997Snapshot) -> Option<crate::remove_pile::RemovePile> {
    (|| {
    let at = payload.index.min(base.piles.len());
    Some(RemovePile { index: at })

    })()
}
