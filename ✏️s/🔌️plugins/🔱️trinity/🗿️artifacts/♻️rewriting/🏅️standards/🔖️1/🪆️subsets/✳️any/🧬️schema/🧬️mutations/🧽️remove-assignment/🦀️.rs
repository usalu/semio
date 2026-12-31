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
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation


pub mod diff {
    //! 🔺️ Sparse diff of `remove-assignment`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::RemoveAssignment, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let key = assignment_key(&payload.var, &payload.property);
        if keyed(&base.rule.assignments, &key).is_none() {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Assignment \"{key}\" is already absent."));
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { assignments: Some(MapDelta::remove(key)), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff
}


pub mod inverse {
    //! ↩️ Inverse of `remove-assignment`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::set_assignment::set_assignment;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::RemoveAssignment, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(keyed(&base.rule.assignments, &assignment_key(&payload.var, &payload.property)).map(|old| set_assignment(old.clone())).into_iter().collect())
    }
    //#endregion 🔖️Inverse
}
