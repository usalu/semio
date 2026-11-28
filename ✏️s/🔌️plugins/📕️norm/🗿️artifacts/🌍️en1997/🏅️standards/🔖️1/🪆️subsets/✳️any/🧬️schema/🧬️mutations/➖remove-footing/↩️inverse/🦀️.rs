use crate::remove_footing::RemoveFooting;
use crate::insert_footing::InsertFooting;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveFooting, base: &En1997Snapshot) -> Option<crate::insert_footing::InsertFooting> {
    (|| {
    let footing = base.footings.get(payload.index).cloned().unwrap_or_else(|| base.footings[0].clone());
    Some(InsertFooting { index: payload.index, footing })

    })()
}
