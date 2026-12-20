//! ↩️ `add-selection-constraint` — undo is `remove-selection-constraint` at the position the constraint landed on.

use crate::remove_selection_constraint;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;

use crate::add_selection_constraint::mutation::AddSelectionConstraint;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &AddSelectionConstraint, base: &Iso16757Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::remove_selection_constraint::mutation::RemoveSelectionConstraint> {
    Ok((|| {
    if payload.constraint.id.is_empty() || base.selection.constraints.iter().any(|entry| entry.id == payload.constraint.id) || payload.index.is_some_and(|index| index > base.selection.constraints.len()) {
        return Vec::new();
    }
    let len = base.selection.constraints.len();
    let at = payload.index.unwrap_or(len);
    vec![Op::from(remove_selection_constraint::mutation::RemoveSelectionConstraint { index: at, expected_id: payload.constraint.id.clone() })]

    })())
}
//#endregion 🔖️Inverse
