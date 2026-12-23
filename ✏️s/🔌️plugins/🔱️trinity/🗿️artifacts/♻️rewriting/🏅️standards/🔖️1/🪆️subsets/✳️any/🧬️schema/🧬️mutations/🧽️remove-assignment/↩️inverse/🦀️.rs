//! ↩️ Inverse of `remove-assignment`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::set_assignment::set_assignment;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::RemoveAssignment, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    Ok(keyed(&base.rule.assignments, &assignment_key(&payload.var, &payload.property)).map(|old| set_assignment(old.clone())).into_iter().collect())
}
//#endregion 🔖️Inverse
