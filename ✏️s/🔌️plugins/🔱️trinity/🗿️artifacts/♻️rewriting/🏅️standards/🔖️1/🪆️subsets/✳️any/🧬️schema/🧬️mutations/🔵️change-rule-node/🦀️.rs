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
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
