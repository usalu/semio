//! 🔺️ Sparse diff builder for `ChangeRule` — an in-place patch at the row's EXISTING index.

use crate::diff::{Wfc2dDiff, Wfc2dOptionalText, Wfc2dRulePatch, Wfc2dRulesDelta, Wfc2dRulesModification};
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn diff(payload: &super::ChangeRule, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let Some(rule) = base.rules.iter().find(|rule| rule.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Rule \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    for tile_id in [&payload.tile_a_id, &payload.tile_b_id] {
        if !base.tiles.iter().any(|tile| &tile.id == tile_id) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Rule \"{}\" references unknown tile \"{tile_id}\".", payload.id), [tile_id.clone()]);
        }
    }
    if payload.relation.as_deref().is_some_and(|relation| relation.trim().is_empty()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Rule \"{}\" may not carry a blank relation; omit it to clear.", payload.id), [payload.id.clone()]);
    }
    if rule.tile_a_id == payload.tile_a_id && rule.tile_b_id == payload.tile_b_id && rule.relation == payload.relation && rule.allowed == payload.allowed {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule \"{}\" already has these fields.", payload.id));
    }
    let patch = Wfc2dRulePatch {
        tile_a_id: (rule.tile_a_id != payload.tile_a_id).then(|| payload.tile_a_id.clone()),
        tile_b_id: (rule.tile_b_id != payload.tile_b_id).then(|| payload.tile_b_id.clone()),
        allowed: (rule.allowed != payload.allowed).then_some(payload.allowed),
        relation: (rule.relation != payload.relation).then(|| Wfc2dOptionalText { value: payload.relation.clone() }),
    };
    protocol::MutationOutcome::new(Wfc2dDiff { rules: Wfc2dRulesDelta { modified: vec![Wfc2dRulesModification { id: payload.id.clone(), patch }], ..Default::default() }, ..Default::default() })
}
