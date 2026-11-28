use crate::insert_slope::InsertSlope;
use crate::remove_slope::RemoveSlope;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertSlope, base: &En1997Snapshot) -> Option<crate::remove_slope::RemoveSlope> {
    (|| {
    let at = payload.index.min(base.slopes.len());
    Some(RemoveSlope { index: at })

    })()
}
