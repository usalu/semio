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
