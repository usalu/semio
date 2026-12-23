//! ↩️ Inverse of `change-rule-edge`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::change_rule_edge::change_rule_edge;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::ChangeRuleEdge, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule_edge::ChangeRuleEdge>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    Ok(base.rule.edge(&payload.edge.var).map(|edge| change_rule_edge(edge.clone())).into_iter().collect())
}
//#endregion 🔖️Inverse
