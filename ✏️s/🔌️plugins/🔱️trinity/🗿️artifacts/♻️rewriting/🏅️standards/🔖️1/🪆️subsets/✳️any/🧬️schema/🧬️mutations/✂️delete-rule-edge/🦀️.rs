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
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation


pub mod diff {
    //! 🔺️ Sparse diff of `delete-rule-edge`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::DeleteRuleEdge, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let var = &payload.var;
        if base.rule.edge(var).is_none() {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule edge \"{var}\" is already absent."));
        }
        let patch = RulePatch { edges: Some(MapDelta::remove(var.clone())), assignments: support::remove_assignments(&base.rule, &[var.as_str()]), ..Default::default() };
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), ..Default::default() })
    }
    //#endregion 🔖️Diff

}


pub mod inverse {
    //! ↩️ Inverse of `delete-rule-edge`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::create_rule_edge;
    use crate::standards::v1::subsets::any::schema::mutations::set_assignment::set_assignment;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::DeleteRuleEdge, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::CreateRuleEdge> + From<crate::standards::v1::subsets::any::schema::mutations::set_assignment::SetAssignment>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        let Some(edge) = base.rule.edge(&payload.var) else {
            return Ok(Vec::new());
        };
        let mut undo: Vec<Op> = base.rule.assignments.iter().filter(|assignment| assignment.var == payload.var).map(|assignment| set_assignment(assignment.clone())).collect();
        undo.push(create_rule_edge(edge.clone()));
        Ok(undo)
    }
    //#endregion 🔖️Inverse

}
