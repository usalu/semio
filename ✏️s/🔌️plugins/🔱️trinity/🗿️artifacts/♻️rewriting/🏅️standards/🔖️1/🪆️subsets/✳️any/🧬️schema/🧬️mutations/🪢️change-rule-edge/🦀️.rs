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
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation


pub mod diff {
    //! 🔺️ Sparse diff of `change-rule-edge`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::support;
    use replication::MapDelta;

    //#region 🔖️Diff
    pub fn diff(payload: &super::ChangeRuleEdge, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let edge = &payload.edge;
        let Some(current) = base.rule.edge(&edge.var) else {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule has no edge \"{}\".", edge.var), [edge.var.clone()]);
        };
        if current == edge {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule edge \"{}\" is already up to date.", edge.var));
        }
        if let Some((code, fault)) = support::edge_fault(&base.rule, edge) {
            return protocol::MutationOutcome::error(code, fault, [edge.var.clone()]);
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { edges: Some(MapDelta::set(edge.var.clone(), edge.clone())), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff

}


pub mod inverse {
    //! ↩️ Inverse of `change-rule-edge`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::change_rule_edge::change_rule_edge;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::ChangeRuleEdge, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule_edge::ChangeRuleEdge>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(base.rule.edge(&payload.edge.var).map(|edge| change_rule_edge(edge.clone())).into_iter().collect())
    }
    //#endregion 🔖️Inverse

}
