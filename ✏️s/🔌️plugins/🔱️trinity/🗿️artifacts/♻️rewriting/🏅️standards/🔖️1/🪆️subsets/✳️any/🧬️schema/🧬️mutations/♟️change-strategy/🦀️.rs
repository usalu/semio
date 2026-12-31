//! ♟️ Rewriting mutation `change-strategy`: replaces the application strategy.
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// ♟️ `change-strategy` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-strategy")]
pub struct ChangeStrategy {
    pub new_strategy: crate::standards::v1::subsets::any::schema::rule::RuleStrategy,
}

/// 🏗️ Builder of `change-strategy` for any aggregate that wraps it.
pub fn change_strategy<Op>(new_strategy: crate::standards::v1::subsets::any::schema::rule::RuleStrategy) -> Op
where
    Op: From<ChangeStrategy>,
{
    Op::from(ChangeStrategy { new_strategy })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for ChangeStrategy
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<ChangeStrategy>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "strategy", kind: "change-strategy", record: "ChangedStrategy" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change rule strategy", "Anwendungsstrategie ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["strategy".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for ChangeStrategy
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<ChangeStrategy>,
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
    //! 🔺️ Sparse diff of `change-strategy`.
    use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Diff
    pub fn diff(payload: &super::ChangeStrategy, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let strategy = &payload.new_strategy;
        if strategy.limits.steps == 0 || strategy.limits.elements == 0 || strategy.limits.matches == 0 {
            return protocol::MutationOutcome::fatal("mutation.invariant", "every limit of a strategy is at least one", ["strategy".to_string()]);
        }
        if &base.rule.strategy == strategy {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The strategy is already up to date.");
        }
        protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { strategy: Some(strategy.clone()), ..Default::default() }), ..Default::default() })
    }
    //#endregion 🔖️Diff

}

pub mod inverse {
    //! ↩️ Inverse of `change-strategy`: concrete mutations built from the base, listed so that replay in reverse order restores it.
    use crate::standards::v1::subsets::any::schema::mutations::change_strategy::change_strategy;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(payload: &super::ChangeStrategy, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::change_strategy::ChangeStrategy>,
    {
        if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {
            return Ok(Vec::new());
        }
        Ok(vec![change_strategy(base.rule.strategy.clone())])
    }
    //#endregion 🔖️Inverse

}
