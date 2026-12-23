//! ✂️ Rewriting mutation `delete-rule-edge`: removes an edge and its assignments.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// ✂️ `delete-rule-edge` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-rule-edge")]
pub struct DeleteRuleEdge {
    pub var: String,
}

/// 🏗️ Builder of `delete-rule-edge` for any aggregate that wraps it.
pub fn delete_rule_edge<Op>(var: String) -> Op
where
    Op: From<DeleteRuleEdge>,
{
    Op::from(DeleteRuleEdge { var })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for DeleteRuleEdge
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<DeleteRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "delete", entity: "rule-edge", kind: "delete-rule-edge", record: "DeletedRuleEdge" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Delete rule edge \"{}\"", self.var), &format!("Regelkante \"{}\" löschen", self.var))
    }
    fn target(&self) -> Vec<String> {
        vec![self.var.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for DeleteRuleEdge
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<DeleteRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
