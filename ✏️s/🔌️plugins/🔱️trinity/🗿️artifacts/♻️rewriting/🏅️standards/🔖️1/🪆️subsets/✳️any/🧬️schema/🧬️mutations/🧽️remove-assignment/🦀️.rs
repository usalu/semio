//! 🧽️ Rewriting mutation `remove-assignment`: removes the assignment of one property of one element.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🧽️ `remove-assignment` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "remove-assignment")]
pub struct RemoveAssignment {
    pub var: String,
    pub property: String,
}

/// 🏗️ Builder of `remove-assignment` for any aggregate that wraps it.
pub fn remove_assignment<Op>(var: String, property: String) -> Op
where
    Op: From<RemoveAssignment>,
{
    Op::from(RemoveAssignment { var, property })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for RemoveAssignment
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<RemoveAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "assignment", kind: "remove-assignment", record: "RemovedAssignment" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Remove assignment {}.{}", self.var, self.property), &format!("Zuweisung {}.{} entfernen", self.var, self.property))
    }
    fn target(&self) -> Vec<String> {
        vec![self.var.clone(), self.property.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for RemoveAssignment
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<RemoveAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
