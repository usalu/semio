//! ↩️ Inverse of `delete-rule-node`: concrete mutations built from the base, listed so that replay in reverse order restores it.
use crate::standards::v1::subsets::any::schema::mutations::create_rule_node::create_rule_node;
use crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::create_rule_edge;
use crate::standards::v1::subsets::any::schema::mutations::set_assignment::set_assignment;
use crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::change_rule_layout_point;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::support;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::DeleteRuleNode, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::create_rule_node::CreateRuleNode> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint>,
{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
        return Ok(Vec::new());
    }
    let Some(node) = base.rule.node(&payload.var) else {
        return Ok(Vec::new());
    };
    let edges = support::incident_edges(&base.rule, &payload.var);
    let owns = |var: &str| var == payload.var || edges.iter().any(|edge| edge.var == var);
    let mut undo: Vec<Op> = base.rule_layout.get(&payload.var).map(|point| change_rule_layout_point(payload.var.clone(), *point)).into_iter().collect();
    undo.extend(base.rule.assignments.iter().filter(|assignment| owns(&assignment.var)).map(|assignment| set_assignment(assignment.clone())));
    undo.extend(edges.iter().map(|edge| create_rule_edge((*edge).clone())));
    undo.push(create_rule_node(node.clone()));
    Ok(undo)
}
//#endregion 🔖️Inverse
