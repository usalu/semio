//! ↩️ Inverse of `edit-condition`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::edit_condition::edit_condition;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::EditCondition, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::edit_condition::EditCondition>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    let previous = match &payload.group {
        None => base.rule.condition.clone(),
        Some(group) => base.rule.group_condition(group).map(str::to_owned),
    };
    Ok(vec![edit_condition(payload.group.clone(), previous)])
}
//#endregion 🔖️Inverse
