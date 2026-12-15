//! 🔺️ Sparse diff builder for `ChangeRule` — an in-place patch at the rule's EXISTING index, refusing a direction another rule of the same pair already owns.

use crate::diff::{Grid2dDiff, Grid2dRulePatch, Grid2dRulesDelta, Grid2dRulesModification};
use crate::schema::snapshot::Grid2dSnapshot;

pub fn diff(payload: &super::ChangeRule, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    let Some(rule) = base.rules.iter().find(|rule| rule.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Rule \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if rule.direction == payload.direction && rule.allowed == payload.allowed {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule \"{}\" already has this direction and permission.", payload.id));
    }
    if let Some(other) = base.rules.iter().find(|other| other.id != rule.id && other.tile_a_id == rule.tile_a_id && other.tile_b_id == rule.tile_b_id && other.direction == payload.direction) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Rule \"{}\" already constrains this pair and direction.", other.id), [other.id.clone()]);
    }
    let patch = Grid2dRulePatch { direction: (rule.direction != payload.direction).then_some(payload.direction), allowed: (rule.allowed != payload.allowed).then_some(payload.allowed), ..Default::default() };
    protocol::MutationOutcome::new(Grid2dDiff { rules: Grid2dRulesDelta { modified: vec![Grid2dRulesModification { id: payload.id.clone(), patch }], ..Default::default() }, ..Default::default() })
}
