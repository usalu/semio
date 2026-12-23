//! ↩️ Inverse of `rename-rule-variable`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::rename_rule_variable::rename_rule_variable;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::RenameRuleVariable, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::rename_rule_variable::RenameRuleVariable>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    Ok(vec![rename_rule_variable(payload.to.clone(), payload.from.clone())])
}
//#endregion 🔖️Inverse
