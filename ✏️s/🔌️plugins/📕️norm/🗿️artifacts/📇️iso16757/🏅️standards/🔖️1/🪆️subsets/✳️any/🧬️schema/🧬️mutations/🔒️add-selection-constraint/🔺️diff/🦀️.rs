//! 🔺️ `add-selection-constraint` — sparse diff construction; an explicit index past the end is `mutation.target-missing`.

use crate::add_selection_constraint::mutation::AddSelectionConstraint;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_artifact_norm_iso16757_diff::{Iso16757Diff, Iso16757SelectionConstraintsRows, Iso16757SelectionConstraintsStep};

//#region 🔖️Diff

pub fn diff(payload: &AddSelectionConstraint, base: &Iso16757Snapshot) -> protocol::MutationOutcome<Iso16757Diff> {
    if payload.constraint.id.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Selection condition requires an identity.", Vec::<String>::new());
    }
    if base.selection.constraints.contains(&payload.constraint) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Selection constraint on \"{}\" already exists.", payload.constraint.property_id));
    }
    if base.selection.constraints.iter().any(|entry| entry.id == payload.constraint.id) {
        return protocol::MutationOutcome::error("mutation.duplicate-id", format!("Selection constraint id \"{}\" already exists.", payload.constraint.id), [payload.constraint.id.clone()]);
    }
    let len = base.selection.constraints.len();
    if let Some(index) = payload.index.filter(|index| *index > len) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Insert index {index} is past the end ({} rows) for \"{}\".", len, payload.constraint.property_id), Vec::<String>::new());
    }
    let at = payload.index.unwrap_or(len);
    protocol::MutationOutcome::new(Iso16757Diff { selection_constraints: Some(Iso16757SelectionConstraintsRows { steps: vec![Iso16757SelectionConstraintsStep::insert(at, payload.constraint.clone())] }), ..Default::default() })
}
//#endregion 🔖️Diff

#[cfg(test)]
mod selection_identity_tests {
    use super::*;
    use semio_s_artifact_norm_iso16757_model::{CatalogueValue, part_1::{ConstraintOperator, SelectionConstraint}};

    #[test]
    fn duplicate_id_is_refused_and_has_no_inverse() {
        let mut base = Iso16757Snapshot::default();
        let row = SelectionConstraint { id: "same".into(), property_id: "p".into(), operator: ConstraintOperator::Equal, value: CatalogueValue::Decimal { value: 1.0 } };
        base.selection.constraints.push(row.clone());
        let mut other = row;
        other.value = CatalogueValue::Decimal { value: 2.0 };
        let payload = AddSelectionConstraint { constraint: other, index: None };
        assert!(matches!(diff(&payload, &base).admit(), protocol::MutationAdmission::Refused(_)));
        assert!(crate::add_selection_constraint::inverse::inverse::<crate::remove_selection_constraint::mutation::RemoveSelectionConstraint>(&payload, &base).unwrap().is_empty());
    }
}
