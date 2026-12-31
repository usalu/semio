//! 🔴️ Rewriting mutation `delete-rule-node`: removes a node with its edges, the assignments of all of them and its layout position.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🔴️ `delete-rule-node` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-rule-node")]
pub struct DeleteRuleNode {
    pub var: String,
}

/// 🏗️ Builder of `delete-rule-node` for any aggregate that wraps it.
pub fn delete_rule_node<Op>(var: String) -> Op
where
    Op: From<DeleteRuleNode>,
{
    Op::from(DeleteRuleNode { var })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for DeleteRuleNode
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<DeleteRuleNode> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule_node::CreateRuleNode> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "delete", entity: "rule-node", kind: "delete-rule-node", record: "DeletedRuleNode" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Delete rule node \"{}\"", self.var), &format!("Regelknoten \"{}\" löschen", self.var))
    }
    fn target(&self) -> Vec<String> {
        vec![self.var.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for DeleteRuleNode
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<DeleteRuleNode> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule_node::CreateRuleNode> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::ChangeRuleLayoutPoint>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation


pub mod diff {
    //! 🔺️ Sparse diff of `delete-rule-node`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::DeleteRuleNode, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let var = &payload.var;
        if base.rule.node(var).is_none() {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule node \"{var}\" is already absent."));
        }
        let edges = support::incident_edges(&base.rule, var);
        let removed: Vec<&str> = std::iter::once(var.as_str()).chain(edges.iter().map(|edge| edge.var.as_str())).collect();
        let mut edge_delta = MapDelta::default();
        for edge in &edges {
            edge_delta.absorb(MapDelta::remove(edge.var.clone()));
        }
        let patch = RulePatch {
            nodes: Some(MapDelta::remove(var.clone())),
            edges: (!edges.is_empty()).then_some(edge_delta),
            assignments: support::remove_assignments(&base.rule, &removed),
            ..Default::default()
        };
        let layout = base.rule_layout.contains_key(var).then(|| MapDelta::remove(var.clone()));
        let outcome = protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), rule_layout: layout, ..Default::default() });
        match edges.is_empty() {
            true => outcome,
            false => outcome.absorb_messages([protocol::MutationMessage::info("mutation.cascade", format!("{} edge(s) of \"{var}\" were removed with it.", edges.len())).at([var.clone()])]),
        }
    }
    //#endregion 🔖️Diff

}


pub mod inverse {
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

}
