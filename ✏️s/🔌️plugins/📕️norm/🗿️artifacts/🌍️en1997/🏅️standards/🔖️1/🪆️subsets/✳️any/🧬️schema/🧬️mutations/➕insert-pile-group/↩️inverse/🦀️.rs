use crate::insert_pile_group::InsertPileGroup;
use crate::remove_pile_group::RemovePileGroup;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertPileGroup, base: &En1997Snapshot) -> Option<crate::remove_pile_group::RemovePileGroup> {
    (|| {
    let at = payload.index.min(base.pile_groups.len());
    Some(RemovePileGroup { index: at })

    })()
}
