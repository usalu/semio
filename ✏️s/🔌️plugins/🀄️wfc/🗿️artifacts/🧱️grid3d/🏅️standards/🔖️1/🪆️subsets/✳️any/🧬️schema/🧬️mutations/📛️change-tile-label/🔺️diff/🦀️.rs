//! 🔺️ Sparse diff builder for `ChangeTileLabel` — an in-place label patch at the tile's EXISTING row.

use crate::diff::{Grid3dDiff, Grid3dOptionalText, Grid3dTilePatch, Grid3dTilesDelta, Grid3dTilesModification};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::ChangeTileLabel, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let Some(index) = tile_index(base, &payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("No tile with id \"{0}\" exists. / Es gibt keine Kachel mit der Id „{0}“.", payload.id), [payload.id.clone()]);
    };
    if payload.label.as_deref().is_some_and(|label| label.trim().is_empty()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Tile \"{0}\" may not carry a blank label; omit it to clear. / Die Kachel „{0}“ darf keine leere Bezeichnung tragen; zum Löschen weglassen.", payload.id), [payload.id.clone()]);
    }
    if base.tiles[index].label == payload.label {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Tile \"{0}\" already carries this label. / Die Kachel „{0}“ hat diese Bezeichnung bereits.", payload.id));
    }
    protocol::MutationOutcome::new(Grid3dDiff { tiles: Grid3dTilesDelta { modified: vec![Grid3dTilesModification { id: payload.id.clone(), patch: Grid3dTilePatch { label: Some(Grid3dOptionalText { value: payload.label.clone() }), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
