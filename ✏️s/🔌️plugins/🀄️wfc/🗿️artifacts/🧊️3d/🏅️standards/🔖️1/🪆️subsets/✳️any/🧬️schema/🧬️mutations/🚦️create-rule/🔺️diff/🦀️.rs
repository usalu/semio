//! 🔺️ Sparse diff builder for `CreateRule` — a real id-keyed upsert into `rules`, placed by id: the position in the payload is a
//! hint, so two people can add different rows at the same time.

use crate::diff::{Wfc3dDiff, Wfc3dRow, Wfc3dRulesDelta};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::CreateRule, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    if base.rules.iter().any(|rule| rule.id == payload.rule.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A rule with id \"{}\" already exists.", payload.rule.id), [payload.rule.id.clone()]);
    }
    if !base.tiles.iter().any(|tile| tile.id == payload.rule.tile_a_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Rule \"{}\" references unknown tile \"{}\".", payload.rule.id, payload.rule.tile_a_id), [payload.rule.tile_a_id.clone()]);
    }
    if !base.tiles.iter().any(|tile| tile.id == payload.rule.tile_b_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Rule \"{}\" references unknown tile \"{}\".", payload.rule.id, payload.rule.tile_b_id), [payload.rule.tile_b_id.clone()]);
    }
    protocol::MutationOutcome::new(Wfc3dDiff { rules: Wfc3dRulesDelta::insertion(Wfc3dRow::insert_at(&base.rules, &payload.rule), payload.rule.clone()), ..Default::default() })
}
