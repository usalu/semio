use crate::insert_uplift_case::InsertUpliftCase;
use crate::remove_uplift_case::RemoveUpliftCase;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertUpliftCase, base: &En1997Snapshot) -> Option<crate::remove_uplift_case::RemoveUpliftCase> {
    (|| {
    let at = payload.index.min(base.uplift_cases.len());
    Some(RemoveUpliftCase { index: at })

    })()
}
