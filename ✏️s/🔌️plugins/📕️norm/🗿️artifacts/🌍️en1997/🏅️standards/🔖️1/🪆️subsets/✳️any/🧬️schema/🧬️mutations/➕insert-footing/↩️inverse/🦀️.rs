use crate::insert_footing::InsertFooting;
use crate::remove_footing::RemoveFooting;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertFooting, base: &En1997Snapshot) -> Option<crate::remove_footing::RemoveFooting> {
    (|| {
    let at = payload.index.min(base.footings.len());
    Some(RemoveFooting { index: at })

    })()
}
