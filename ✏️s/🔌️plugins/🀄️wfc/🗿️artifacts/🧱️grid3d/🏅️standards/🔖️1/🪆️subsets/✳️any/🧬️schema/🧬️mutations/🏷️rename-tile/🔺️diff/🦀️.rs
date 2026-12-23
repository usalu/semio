//! 🔺️ Sparse diff builder for `RenameTile` — the tile row leaves its position and re-lands at its canonical position under the new id; every rule and pin naming it is patched in place.

use crate::diff::{Grid3dDiff, Grid3dPinnedDelta, Grid3dPinnedModification, Grid3dPinnedPatch, Grid3dRestrictedDelta, Grid3dRestrictedModification, Grid3dRestrictedPatch, Grid3dRulePatch, Grid3dRulesDelta, Grid3dRulesModification, Grid3dTilesDelta};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::RenameTile, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let Some(index) = tile_index(base, &payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("No tile with id \"{0}\" exists. / Es gibt keine Kachel mit der Id „{0}“.", payload.id), [payload.id.clone()]);
    };
    if payload.new_id.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A tile id cannot be empty. / Eine Kachel-Id darf nicht leer sein.", [String::new()]);
    }
    if payload.new_id == payload.id {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Tile \"{0}\" already has this id. / Die Kachel „{0}“ hat diese Id bereits.", payload.id));
    }
    if tile_index(base, &payload.new_id).is_some() {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A tile with id \"{0}\" already exists. / Eine Kachel mit der Id „{0}“ existiert bereits.", payload.new_id), [payload.new_id.clone()]);
    }
    let renamed = Grid3dTile { id: payload.new_id.clone(), ..base.tiles[index].clone() };
    let landing = base.tiles.iter().filter(|tile| tile.id != payload.id).position(|tile| tile.id >= renamed.id).unwrap_or(base.tiles.len() - 1);
    let mut tiles = Grid3dTilesDelta::removal(&base.tiles, index);
    tiles.inserted = Grid3dTilesDelta::insertion(landing, renamed).inserted;
    let rules = base.rules.iter().filter(|rule| rule.tile_a_id == payload.id || rule.tile_b_id == payload.id).map(|rule| Grid3dRulesModification {
        id: rule.id.clone(),
        patch: Grid3dRulePatch { tile_a_id: (rule.tile_a_id == payload.id).then(|| payload.new_id.clone()), tile_b_id: (rule.tile_b_id == payload.id).then(|| payload.new_id.clone()), ..Default::default() },
    });
    let pinned = base.pinned.iter().filter(|cell| cell.tile_id == payload.id).map(|cell| Grid3dPinnedModification { id: cell_key(cell.x, cell.y, cell.z), patch: Grid3dPinnedPatch { tile_id: Some(payload.new_id.clone()) } });
    let restricted = base.restricted.iter().filter(|cell| cell.tile_ids.contains(&payload.id)).map(|cell| {
        let mut tile_ids: Vec<String> = cell.tile_ids.iter().map(|id| if *id == payload.id { payload.new_id.clone() } else { id.clone() }).collect();
        tile_ids.sort();
        Grid3dRestrictedModification { id: cell_key(cell.x, cell.y, cell.z), patch: Grid3dRestrictedPatch { tile_ids: Some(tile_ids) } }
    });
    protocol::MutationOutcome::new(Grid3dDiff { restricted: Grid3dRestrictedDelta { modified: restricted.collect(), ..Default::default() }, tiles, rules: Grid3dRulesDelta { modified: rules.collect(), ..Default::default() }, pinned: Grid3dPinnedDelta { modified: pinned.collect(), ..Default::default() }, ..Default::default() })
}
