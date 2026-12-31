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
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation


pub mod diff {
    //! 🔺️ Sparse diff of `create-rule-edge`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::CreateRuleEdge, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let edge = &payload.edge;
        if let Some(fault) = support::variable_fault(&edge.var) {
            return protocol::MutationOutcome::fatal("mutation.invariant", fault, [edge.var.clone()]);
        }
        if base.rule.declares(&edge.var) {
            return protocol::MutationOutcome::error("mutation.duplicate-id", format!("The rule already declares the variable \"{}\".", edge.var), [edge.var.clone()]);
        }
        if let Some((code, fault)) = support::edge_fault(&base.rule, edge) {
            return protocol::MutationOutcome::error(code, fault, [edge.var.clone()]);
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { edges: Some(MapDelta::set(edge.var.clone(), edge.clone())), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff

}


pub mod inverse {
    //! ↩️ Inverse of `create-rule-edge`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::delete_rule_edge::delete_rule_edge;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::CreateRuleEdge, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::delete_rule_edge::DeleteRuleEdge>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(vec![delete_rule_edge(payload.edge.var.clone())])
    }
    //#endregion 🔖️Inverse

}
