//! 📝️ Rewriting mutation `set-assignment`: writes the expression assigned to one property of one element.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 📝️ `set-assignment` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-assignment")]
pub struct SetAssignment {
    pub assignment: crate::standards::v1::subsets::any::schema::rule::RuleAssignment,
}

/// 🏗️ Builder of `set-assignment` for any aggregate that wraps it.
pub fn set_assignment<Op>(assignment: crate::standards::v1::subsets::any::schema::rule::RuleAssignment) -> Op
where
    Op: From<SetAssignment>,
{
    Op::from(SetAssignment { assignment })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for SetAssignment
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<SetAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::remove_assignment::RemoveAssignment>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "assignment", kind: "set-assignment", record: "SetAssignment" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set assignment {}.{}", self.assignment.var, self.assignment.property), &format!("Zuweisung {}.{} setzen", self.assignment.var, self.assignment.property))
    }
    fn target(&self) -> Vec<String> {
        vec![self.assignment.var.clone(), self.assignment.property.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for SetAssignment
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<SetAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::remove_assignment::RemoveAssignment>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
