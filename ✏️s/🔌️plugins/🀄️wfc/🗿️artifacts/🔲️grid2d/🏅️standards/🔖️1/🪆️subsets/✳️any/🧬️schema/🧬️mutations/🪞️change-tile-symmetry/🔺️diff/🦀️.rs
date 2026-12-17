//! 🔺️ Sparse diff builder for `ChangeTileSymmetry` — an in-place class patch at the tile's EXISTING index.

use crate::diff::{Grid2dDiff, Grid2dTilePatch, Grid2dTilesDelta, Grid2dTilesModification};
use crate::schema::snapshot::Grid2dSnapshot;

pub fn diff(payload: &super::ChangeTileSymmetry, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if tile.symmetry == payload.symmetry {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Tile \"{}\" already carries this symmetry.", payload.id));
    }
    protocol::MutationOutcome::new(Grid2dDiff { tiles: Grid2dTilesDelta { modified: vec![Grid2dTilesModification { id: payload.id.clone(), patch: Grid2dTilePatch { symmetry: Some(payload.symmetry), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
