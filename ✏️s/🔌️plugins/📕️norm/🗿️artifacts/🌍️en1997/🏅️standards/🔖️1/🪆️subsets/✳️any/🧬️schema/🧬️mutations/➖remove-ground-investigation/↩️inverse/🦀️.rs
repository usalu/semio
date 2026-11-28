use crate::remove_ground_investigation::RemoveGroundInvestigation;
use crate::insert_ground_investigation::InsertGroundInvestigation;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveGroundInvestigation, base: &En1997Snapshot) -> Option<crate::insert_ground_investigation::InsertGroundInvestigation> {
    (|| {
    match base.investigations.get(payload.index).cloned() {
        Some(investigation) => Some(InsertGroundInvestigation { index: payload.index, investigation }),
        None => None,
    }

    })()
}
