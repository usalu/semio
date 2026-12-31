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
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation


pub mod diff {
    //! 🔺️ Sparse diff of `set-assignment`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::SetAssignment, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let assignment = &payload.assignment;
        if let Some(fault) = support::property_fault(&assignment.property) {
            return protocol::MutationOutcome::fatal("mutation.invariant", fault, [assignment.property.clone()]);
        }
        if !base.rule.declares(&assignment.var) {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule declares no variable \"{}\".", assignment.var), [assignment.var.clone()]);
        }
        let key = assignment_key(&assignment.var, &assignment.property);
        if keyed(&base.rule.assignments, &key) == Some(assignment) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Assignment \"{key}\" is already up to date."));
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { assignments: Some(MapDelta::set(key, assignment.clone())), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff
}


pub mod inverse {
    //! ↩️ Inverse of `set-assignment`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::set_assignment::set_assignment;
    use crate::standards::v1::subsets::any::schema::mutations::remove_assignment::remove_assignment;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::rule::{assignment_key, keyed};

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::SetAssignment, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment> + From<crate::standards::v1::subsets::any::schema::mutations::remove_assignment::RemoveAssignment>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        let assignment = &payload.assignment;
        Ok(vec![match keyed(&base.rule.assignments, &assignment_key(&assignment.var, &assignment.property)) {
            Some(old) => set_assignment(old.clone()),
            None => remove_assignment(assignment.var.clone(), assignment.property.clone()),
        }])
    }
    //#endregion 🔖️Inverse
}
