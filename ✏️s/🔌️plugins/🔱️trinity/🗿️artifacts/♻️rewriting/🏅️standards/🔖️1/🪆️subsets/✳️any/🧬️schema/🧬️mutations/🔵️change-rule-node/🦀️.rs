//! 🔵️ Rewriting mutation `change-rule-node`: replaces the node with the same variable: kind, role, group, ensure and ports.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🔵️ `change-rule-node` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-rule-node")]
pub struct ChangeRuleNode {
    pub node: crate::standards::v1::subsets::any::schema::rule::RuleNode,
}

/// 🏗️ Builder of `change-rule-node` for any aggregate that wraps it.
pub fn change_rule_node<Op>(node: crate::standards::v1::subsets::any::schema::rule::RuleNode) -> Op
where
    Op: From<ChangeRuleNode>,
{
    Op::from(ChangeRuleNode { node })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for ChangeRuleNode
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<ChangeRuleNode>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "rule-node", kind: "change-rule-node", record: "ChangedRuleNode" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change rule node \"{}\"", self.node.var), &format!("Regelknoten \"{}\" ändern", self.node.var))
    }
    fn target(&self) -> Vec<String> {
        vec![self.node.var.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for ChangeRuleNode
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<ChangeRuleNode>,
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
    //! 🔺️ Sparse diff of `change-rule-node`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::ChangeRuleNode, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let node = &payload.node;
        if let Some(fault) = support::node_fault(node) {
            return protocol::MutationOutcome::fatal("mutation.invariant", fault, [node.var.clone()]);
        }
        let Some(current) = base.rule.node(&node.var) else {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule has no node \"{}\".", node.var), [node.var.clone()]);
        };
        if current == node {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule node \"{}\" is already up to date.", node.var));
        }
        if let Some((code, fault)) = support::incidence_fault(&base.rule, node) {
            return protocol::MutationOutcome::error(code, fault, [node.var.clone()]);
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { nodes: Some(MapDelta::set(node.var.clone(), node.clone())), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff

}


pub mod inverse {
    //! ↩️ Inverse of `change-rule-node`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::change_rule_node::change_rule_node;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::ChangeRuleNode, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule_node::ChangeRuleNode>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(base.rule.node(&payload.node.var).map(|node| change_rule_node(node.clone())).into_iter().collect())
    }
    //#endregion 🔖️Inverse

}
