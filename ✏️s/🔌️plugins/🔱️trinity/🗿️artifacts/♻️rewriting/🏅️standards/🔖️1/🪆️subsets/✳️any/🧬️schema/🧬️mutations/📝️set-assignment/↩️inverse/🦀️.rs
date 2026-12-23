//! ↩️ Inverse of `set-assignment`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::set_assignment::set_assignment;
use crate::standards::v1::subsets::any::schema::mutations::remove_assignment::remove_assignment;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::SetAssignment, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::remove_assignment::RemoveAssignment>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    let assignment = &payload.assignment;
    Ok(vec![match keyed(&base.rule.assignments, &assignment_key(&assignment.var, &assignment.property)) {
        Some(old) => set_assignment(old.clone()),
        None => remove_assignment(assignment.var.clone(), assignment.property.clone()),
    }])
}
//#endregion 🔖️Inverse
