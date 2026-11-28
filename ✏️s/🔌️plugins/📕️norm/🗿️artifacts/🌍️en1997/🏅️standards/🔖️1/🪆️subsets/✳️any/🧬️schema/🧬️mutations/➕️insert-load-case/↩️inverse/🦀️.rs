use crate::insert_load_case::InsertLoadCase;
use crate::remove_load_case::RemoveLoadCase;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &InsertLoadCase, base: &En1997Snapshot) -> Option<crate::remove_load_case::RemoveLoadCase> {
    let at = base.footings.iter().find(|row| row.id == payload.footing_id).map_or(0, |parent| payload.index.min(parent.load_cases.len()));
    Some(RemoveLoadCase { footing_id: payload.footing_id.clone(), index: at })
}
