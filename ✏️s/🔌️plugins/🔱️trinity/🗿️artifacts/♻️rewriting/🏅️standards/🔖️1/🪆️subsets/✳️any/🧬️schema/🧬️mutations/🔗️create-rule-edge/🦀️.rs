//! 🔗️ Rewriting mutation `create-rule-edge`: adds one edge between two nodes of the rule graph.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🔗️ `create-rule-edge` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-rule-edge")]
pub struct CreateRuleEdge {
    pub edge: crate::standards::v1::subsets::any::schema::rule::RuleEdge,
}

/// 🏗️ Builder of `create-rule-edge` for any aggregate that wraps it.
pub fn create_rule_edge<Op>(edge: crate::standards::v1::subsets::any::schema::rule::RuleEdge) -> Op
where
    Op: From<CreateRuleEdge>,
{
    Op::from(CreateRuleEdge { edge })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for CreateRuleEdge
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::delete_rule_edge::DeleteRuleEdge>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "create", entity: "rule-edge", kind: "create-rule-edge", record: "CreatedRuleEdge" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Add rule edge \"{}\"", self.edge.var), &format!("Regelkante \"{}\" hinzufügen", self.edge.var))
    }
    fn target(&self) -> Vec<String> {
        vec![self.edge.var.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for CreateRuleEdge
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::delete_rule_edge::DeleteRuleEdge>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
