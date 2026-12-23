//! ↩️ Inverse of `create-rule-edge`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::delete_rule_edge::delete_rule_edge;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::CreateRuleEdge, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::delete_rule_edge::DeleteRuleEdge>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    Ok(vec![delete_rule_edge(payload.edge.var.clone())])
}
//#endregion 🔖️Inverse
