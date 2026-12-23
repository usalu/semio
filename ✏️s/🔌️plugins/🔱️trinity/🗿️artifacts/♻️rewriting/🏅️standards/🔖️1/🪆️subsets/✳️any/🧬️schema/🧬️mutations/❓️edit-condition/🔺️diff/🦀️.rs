//! 🔺️ Sparse diff of `edit-condition`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::EditCondition, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    if base.rule.condition == payload.new_condition {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The condition is already up to date.");
    }
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { condition: Some(payload.new_condition.clone()), ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
