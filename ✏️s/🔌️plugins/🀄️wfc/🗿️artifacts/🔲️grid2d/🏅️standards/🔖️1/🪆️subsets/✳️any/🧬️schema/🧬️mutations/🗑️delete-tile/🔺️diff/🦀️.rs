//! 🔺️ Sparse diff builder for `DeleteTile` — removes the tile AND cascades to every rule naming it
//! every cell pinned to it and its place in every restriction (an emptied restriction goes).

use crate::diff::{cell_id, Grid2dDiff, Grid2dPinnedDelta, Grid2dRestrictedDelta, Grid2dRestrictedModification, Grid2dRestrictedPatch, Grid2dRestrictedRemoval, Grid2dRulesDelta, Grid2dTilesDelta};
use crate::schema::snapshot::Grid2dSnapshot;

pub fn diff(payload: &super::DeleteTile, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    if !base.tiles.iter().any(|tile| tile.id == payload.id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    }
    let rules_removed: Vec<usize> = base.rules.iter().enumerate().filter(|(_, rule)| rule.tile_a_id == payload.id || rule.tile_b_id == payload.id).map(|(index, _)| index).collect();
    let pinned_removed: Vec<usize> = base.pinned.iter().enumerate().filter(|(_, cell)| cell.tile_id == payload.id).map(|(index, _)| index).collect();
    let mut restricted = Grid2dRestrictedDelta::default();
    for (index, cell) in base.restricted.iter().enumerate().filter(|(_, cell)| cell.tile_ids.contains(&payload.id)) {
        let id = cell_id(cell.x, cell.y);
        let tile_ids: Vec<String> = cell.tile_ids.iter().filter(|tile_id| **tile_id != payload.id).cloned().collect();
        if tile_ids.is_empty() {
            restricted.removed.push(Grid2dRestrictedRemoval { id, index });
        } else {
            restricted.modified.push(Grid2dRestrictedModification { id, patch: Grid2dRestrictedPatch { tile_ids: Some(tile_ids) } });
        }
    }
    restricted.modified.sort_by(|left, right| left.id.cmp(&right.id));
    let cascaded = rules_removed.len() + pinned_removed.len() + restricted.removed.len() + restricted.modified.len();
    let tile = base.tiles.iter().position(|tile| tile.id == payload.id).unwrap_or(usize::MAX);
    let outcome = protocol::MutationOutcome::new(Grid2dDiff { tiles: Grid2dTilesDelta::removal(&base.tiles, tile), rules: Grid2dRulesDelta::removals(&base.rules, &rules_removed), pinned: Grid2dPinnedDelta::removals(&base.pinned, &pinned_removed), restricted, ..Default::default() });
    if cascaded == 0 {
        outcome
    } else {
        outcome.info("mutation.cascade", format!("Deleting tile \"{}\" also changed {cascaded} dependent row(s).", payload.id))
    }
}
