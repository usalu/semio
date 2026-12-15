//! 🔺️ Sparse diff builder for `ChangeTileLabel` — an in-place label patch at the tile's EXISTING index.

use crate::diff::{Grid2dDiff, Grid2dOptionalText, Grid2dTilePatch, Grid2dTilesDelta, Grid2dTilesModification};
use crate::schema::snapshot::Grid2dSnapshot;

pub fn diff(payload: &super::ChangeTileLabel, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if payload.label.as_deref().is_some_and(|label| label.trim().is_empty()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Tile \"{}\" may not carry a blank label; omit it to clear.", payload.id), [payload.id.clone()]);
    }
    if tile.label == payload.label {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Tile \"{}\" already carries this label.", payload.id));
    }
    protocol::MutationOutcome::new(Grid2dDiff { tiles: Grid2dTilesDelta { modified: vec![Grid2dTilesModification { id: payload.id.clone(), patch: Grid2dTilePatch { label: Some(Grid2dOptionalText { value: payload.label.clone() }), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
