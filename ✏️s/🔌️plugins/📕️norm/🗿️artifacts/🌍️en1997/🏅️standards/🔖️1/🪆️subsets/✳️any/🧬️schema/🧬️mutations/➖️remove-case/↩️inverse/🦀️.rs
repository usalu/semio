use crate::remove_case::RemoveCase;
use crate::insert_case;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveCase, base: &En1997Snapshot) -> Option<crate::insert_case::InsertCase> {
    (|| {
    let Some((index, case)) = base.cases.iter().enumerate().find(|(_, case)| case.id == payload.id) else { return None; };
    Some(insert_case::InsertCase { index, case: case.clone() })

    })()
}
