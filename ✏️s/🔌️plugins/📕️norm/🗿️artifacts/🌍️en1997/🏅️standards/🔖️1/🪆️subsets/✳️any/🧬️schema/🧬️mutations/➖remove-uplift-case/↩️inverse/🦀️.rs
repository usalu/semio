use crate::remove_uplift_case::RemoveUpliftCase;
use crate::insert_uplift_case::InsertUpliftCase;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveUpliftCase, base: &En1997Snapshot) -> Option<crate::insert_uplift_case::InsertUpliftCase> {
    (|| {
    match base.uplift_cases.get(payload.index).cloned() {
        Some(uplift_case) => Some(InsertUpliftCase { index: payload.index, uplift_case }),
        None => None,
    }

    })()
}
