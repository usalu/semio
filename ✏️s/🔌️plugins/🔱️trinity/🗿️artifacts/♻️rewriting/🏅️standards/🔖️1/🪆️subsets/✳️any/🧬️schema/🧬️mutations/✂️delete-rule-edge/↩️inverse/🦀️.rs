//! ↩️ Inverse of `delete-rule-edge`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::create_rule_edge;
use crate::standards::v1::subsets::any::schema::mutations::set_assignment::set_assignment;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::DeleteRuleEdge, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    let Some(edge) = base.rule.edge(&payload.var) else {
        return Ok(Vec::new());
    };
    let mut undo: Vec<Op> = base.rule.assignments.iter().filter(|assignment| assignment.var == payload.var).map(|assignment| set_assignment(assignment.clone())).collect();
    undo.push(create_rule_edge(edge.clone()));
    Ok(undo)
}
//#endregion 🔖️Inverse
