use crate::remove_test_profile::RemoveTestProfile;
use crate::insert_test_profile::InsertTestProfile;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveTestProfile, base: &En1997Snapshot) -> Option<crate::insert_test_profile::InsertTestProfile> {
    match base.piles.iter().find(|row| row.id == payload.pile_id).and_then(|parent| parent.test_profiles.get(payload.index).cloned()) {
        Some(test_profile) => Some(InsertTestProfile { pile_id: payload.pile_id.clone(), index: payload.index, test_profile }),
        None => None,
    }
}
