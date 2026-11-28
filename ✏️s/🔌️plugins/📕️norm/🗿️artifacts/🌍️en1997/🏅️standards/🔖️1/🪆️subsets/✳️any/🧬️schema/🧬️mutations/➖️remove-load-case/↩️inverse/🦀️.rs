use crate::remove_load_case::RemoveLoadCase;
use crate::insert_load_case::InsertLoadCase;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &RemoveLoadCase, base: &En1997Snapshot) -> Option<crate::insert_load_case::InsertLoadCase> {
    match base.footings.iter().find(|row| row.id == payload.footing_id).and_then(|parent| parent.load_cases.get(payload.index).cloned()) {
        Some(load_case) => Some(InsertLoadCase { footing_id: payload.footing_id.clone(), index: payload.index, load_case }),
        None => None,
    }
}
