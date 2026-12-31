//! 🟢️ Rewriting mutation `create-rule-node`: adds one node to the rule graph.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🟢️ `create-rule-node` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-rule-node")]
pub struct CreateRuleNode {
    pub node: crate::standards::v1::subsets::any::schema::rule::RuleNode,
}

/// 🏗️ Builder of `create-rule-node` for any aggregate that wraps it.
pub fn create_rule_node<Op>(node: crate::standards::v1::subsets::any::schema::rule::RuleNode) -> Op
where
    Op: From<CreateRuleNode>,
{
    Op::from(CreateRuleNode { node })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for CreateRuleNode
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<CreateRuleNode> + From<crate::standards::v1::subsets::any::schema::mutations::delete_rule_node::DeleteRuleNode>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "create", entity: "rule-node", kind: "create-rule-node", record: "CreatedRuleNode" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Add rule node \"{}\"", self.node.var), &format!("Regelknoten \"{}\" hinzufügen", self.node.var))
    }
    fn target(&self) -> Vec<String> {
        vec![self.node.var.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for CreateRuleNode
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<CreateRuleNode> + From<crate::standards::v1::subsets::any::schema::mutations::delete_rule_node::DeleteRuleNode>,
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
    //! 🔺️ Sparse diff of `create-rule-node`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::CreateRuleNode, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let node = &payload.node;
        if let Some(fault) = support::node_fault(node) {
            return protocol::MutationOutcome::fatal("mutation.invariant", fault, [node.var.clone()]);
        }
        if base.rule.declares(&node.var) {
            return protocol::MutationOutcome::error("mutation.duplicate-id", format!("The rule already declares the variable \"{}\".", node.var), [node.var.clone()]);
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { nodes: Some(MapDelta::set(node.var.clone(), node.clone())), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff

}


pub mod inverse {
    //! ↩️ Inverse of `create-rule-node`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::delete_rule_node::delete_rule_node;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::CreateRuleNode, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::delete_rule_node::DeleteRuleNode>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(vec![delete_rule_node(payload.node.var.clone())])
    }
    //#endregion 🔖️Inverse

}
