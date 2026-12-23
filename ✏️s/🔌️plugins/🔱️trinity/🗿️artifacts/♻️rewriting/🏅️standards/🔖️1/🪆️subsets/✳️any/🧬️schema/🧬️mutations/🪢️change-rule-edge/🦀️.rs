//! 🪢️ Rewriting mutation `change-rule-edge`: replaces the edge with the same variable.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🪢️ `change-rule-edge` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-rule-edge")]
pub struct ChangeRuleEdge {
    pub edge: crate::standards::v1::subsets::any::schema::rule::RuleEdge,
}

/// 🏗️ Builder of `change-rule-edge` for any aggregate that wraps it.
pub fn change_rule_edge<Op>(edge: crate::standards::v1::subsets::any::schema::rule::RuleEdge) -> Op
where
    Op: From<ChangeRuleEdge>,
{
    Op::from(ChangeRuleEdge { edge })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for ChangeRuleEdge
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<ChangeRuleEdge>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "rule-edge", kind: "change-rule-edge", record: "ChangedRuleEdge" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change rule edge \"{}\"", self.edge.var), &format!("Regelkante \"{}\" ändern", self.edge.var))
    }
    fn target(&self) -> Vec<String> {
        vec![self.edge.var.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for ChangeRuleEdge
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<ChangeRuleEdge>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
