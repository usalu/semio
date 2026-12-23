//! 🔺️ Sparse diff builder for `ChangeRule` — an in-place field patch at the rule's EXISTING row; only the fields that differ are written.

use crate::diff::{Grid3dDiff, Grid3dRulePatch, Grid3dRulesDelta, Grid3dRulesModification};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::ChangeRule, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let Some(rule) = base.rules.iter().find(|rule| rule.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("No rule with id \"{0}\" exists. / Es gibt keine Regel mit der Id „{0}“.", payload.id), [payload.id.clone()]);
    };
    for tile in [&payload.tile_a_id, &payload.tile_b_id] {
        if tile_index(base, tile).is_none() {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Rule \"{0}\" names unknown tile \"{tile}\". / Die Regel „{0}“ nennt die unbekannte Kachel „{tile}“.", payload.id), [tile.clone()]);
        }
    }
    let patch = Grid3dRulePatch {
        tile_a_id: (rule.tile_a_id != payload.tile_a_id).then(|| payload.tile_a_id.clone()),
        tile_b_id: (rule.tile_b_id != payload.tile_b_id).then(|| payload.tile_b_id.clone()),
        direction: (rule.direction != payload.direction).then_some(payload.direction),
        allowed: (rule.allowed != payload.allowed).then_some(payload.allowed),
    };
    if protocol::list_delta::RowPatch::<Grid3dRule>::is_empty(&patch) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule \"{0}\" already carries these values. / Die Regel „{0}“ hat diese Werte bereits.", payload.id));
    }
    protocol::MutationOutcome::new(Grid3dDiff { rules: Grid3dRulesDelta { modified: vec![Grid3dRulesModification { id: payload.id.clone(), patch }], ..Default::default() }, ..Default::default() })
}
