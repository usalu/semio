//! 🔺️ Sparse diff builder for `CreateRule` — an id-keyed delta over `Grid3dSnapshot`, never a
//! whole-snapshot capture.

use crate::diff::{Grid3dDiff, Grid3dRow, Grid3dRulesDelta};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::CreateRule, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    if payload.rule.id.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A rule id cannot be empty. / Eine Regel-Id darf nicht leer sein.", [String::new()]);
    }
    if base.rules.iter().any(|rule| rule.id == payload.rule.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A rule with id \"{0}\" already exists. / Eine Regel mit der Id „{0}“ existiert bereits.", payload.rule.id), [payload.rule.id.clone()]);
    }
    if base.rules.len() >= MAX_GRID3D_RULES {
        return protocol::MutationOutcome::fatal("mutation.limit", format!("A document holds at most {MAX_GRID3D_RULES} rules. / Ein Dokument fasst höchstens {MAX_GRID3D_RULES} Regeln."), [payload.rule.id.clone()]);
    }
    for tile in [&payload.rule.tile_a_id, &payload.rule.tile_b_id] {
        if !base.tiles.iter().any(|candidate| &candidate.id == tile) {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Rule \"{0}\" names unknown tile \"{tile}\". / Die Regel „{0}“ nennt die unbekannte Kachel „{tile}“.", payload.rule.id), [tile.clone()]);
        }
    }
    protocol::MutationOutcome::new(Grid3dDiff { rules: Grid3dRulesDelta::insertion(Grid3dRow::insert_at(&base.rules, &payload.rule), payload.rule.clone()), ..Default::default() })
}
