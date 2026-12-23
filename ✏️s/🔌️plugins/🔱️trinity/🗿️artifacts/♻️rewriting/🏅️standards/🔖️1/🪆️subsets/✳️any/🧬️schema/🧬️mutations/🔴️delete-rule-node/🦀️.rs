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
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
