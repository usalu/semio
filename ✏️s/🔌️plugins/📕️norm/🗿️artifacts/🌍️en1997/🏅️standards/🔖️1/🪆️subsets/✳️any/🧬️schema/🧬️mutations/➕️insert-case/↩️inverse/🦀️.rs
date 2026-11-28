use crate::insert_case::InsertCase;
use crate::remove_case;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertCase, _base: &En1997Snapshot) -> Option<crate::remove_case::RemoveCase> {
    (|| {
    Some(remove_case::RemoveCase { id: payload.case.id.clone() })

    })()
}
