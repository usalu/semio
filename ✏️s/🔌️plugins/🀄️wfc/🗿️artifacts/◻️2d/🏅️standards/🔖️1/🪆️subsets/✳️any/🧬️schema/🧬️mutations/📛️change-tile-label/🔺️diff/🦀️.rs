//! 🔺️ Sparse diff builder for `ChangeTileLabel` — an in-place patch at the row's EXISTING index.

use crate::diff::{Wfc2dDiff, Wfc2dOptionalText, Wfc2dTilePatch, Wfc2dTilesDelta, Wfc2dTilesModification};
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn diff(payload: &super::ChangeTileLabel, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.tile_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{}\" does not exist.", payload.tile_id), [payload.tile_id.clone()]);
    };
    if payload.label.as_deref().is_some_and(|label| label.trim().is_empty()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Tile \"{}\" may not carry a blank label; omit it to clear.", payload.tile_id), [payload.tile_id.clone()]);
    }
    if tile.label == payload.label {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Tile \"{}\" already carries this label.", payload.tile_id));
    }
    protocol::MutationOutcome::new(Wfc2dDiff { tiles: Wfc2dTilesDelta { modified: vec![Wfc2dTilesModification { id: payload.tile_id.clone(), patch: Wfc2dTilePatch { label: Some(Wfc2dOptionalText { value: payload.label.clone() }), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
