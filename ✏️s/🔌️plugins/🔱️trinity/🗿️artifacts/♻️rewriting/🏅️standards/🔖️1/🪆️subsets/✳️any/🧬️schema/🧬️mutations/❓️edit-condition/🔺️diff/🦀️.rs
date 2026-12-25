//! 🔺️ Sparse diff of `edit-condition`.
use crate::standards::v1::subsets::any::schema::diff::{RewritingDiff, RulePatch};
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::rule::RuleGroup;
use replication::MapDelta;

//#region 🔖️Diff
pub fn diff(payload: &super::EditCondition, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
    let current = match &payload.group {
        None => base.rule.condition.as_deref(),
        Some(group) => base.rule.group_condition(group),
    };
    if current == payload.new_condition.as_deref() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The condition is already up to date.");
    }
    let patch = match &payload.group {
        None => RulePatch { condition: Some(payload.new_condition.clone()), ..Default::default() },
        Some(group) => {
            if payload.new_condition.is_some() && !base.rule.forbidden_groups().contains(group.as_str()) {
                return protocol::MutationOutcome::error("mutation.target-missing", format!("The rule has no forbidden group \"{group}\"."), [group.clone()]);
            }
            let delta = match &payload.new_condition {
                Some(text) => MapDelta::set(group.clone(), RuleGroup { name: group.clone(), condition: Some(text.clone()) }),
                None => MapDelta::remove(group.clone()),
            };
            RulePatch { groups: Some(delta), ..Default::default() }
        }
    };
    protocol::MutationOutcome::new(RewritingDiff { rule: Some(patch), ..Default::default() })
}
//#endregion 🔖️Diff
