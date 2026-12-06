use crate::mutations::change_selected_check_id::ChangeSelectedCheckId;
use crate::diff::{NormResultsWindowConfigDiff, SelectedCheck};
use crate::schema::NormResultsWindowConfig;

pub fn diff(payload: &ChangeSelectedCheckId, base: &NormResultsWindowConfig) -> protocol::MutationOutcome<NormResultsWindowConfigDiff> {
    if base.selected_check_id == payload.id {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Selected check id is already this value.");
    }
    protocol::MutationOutcome::new(NormResultsWindowConfigDiff { selected_check: Some(SelectedCheck { id: payload.id.clone() }) })
}
