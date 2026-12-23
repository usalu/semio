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
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
