//! 🔺️ Builds a sparse removal diff for the identified selection constraint at its observed position.

use crate::remove_selection_constraint::mutation::RemoveSelectionConstraint;
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_1::SelectionConstraint};
use semio_s_artifact_norm_iso16757_diff::{Iso16757Diff, Iso16757SelectionConstraintsRows, Iso16757SelectionConstraintsStep};

//#region 🔖️Diff

pub(super) fn selected_constraint<'a>(payload: &RemoveSelectionConstraint, base: &'a Iso16757Snapshot) -> Option<&'a SelectionConstraint> {
    let rows = &base.selection.constraints;
    rows.get(payload.index).filter(|row| {
        !payload.expected_id.is_empty()
            && row.id == payload.expected_id
            && rows.iter().filter(|entry| entry.id == payload.expected_id).nth(1).is_none()
    })
}

pub fn diff(payload: &RemoveSelectionConstraint, base: &Iso16757Snapshot) -> protocol::MutationOutcome<Iso16757Diff> {
    let Some(row) = selected_constraint(payload, base) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Selection constraint {:?} does not uniquely match position #{}.", payload.expected_id, payload.index), [payload.index.to_string()]);
    };
    protocol::MutationOutcome::new(Iso16757Diff { selection_constraints: Some(Iso16757SelectionConstraintsRows { steps: vec![Iso16757SelectionConstraintsStep::remove(payload.index, row.id.clone())] }), ..Default::default() })
}
