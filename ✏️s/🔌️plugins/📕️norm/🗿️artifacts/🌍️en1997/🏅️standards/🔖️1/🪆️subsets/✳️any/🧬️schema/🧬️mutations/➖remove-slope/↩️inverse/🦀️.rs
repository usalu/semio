use crate::remove_slope::RemoveSlope;
use crate::insert_slope::InsertSlope;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveSlope, base: &En1997Snapshot) -> Option<crate::insert_slope::InsertSlope> {
    (|| {
    match base.slopes.get(payload.index).cloned() {
        Some(slope) => Some(InsertSlope { index: payload.index, slope }),
        None => None,
    }

    })()
}
