//! 🔺️ Sparse diff builder for `CreateTile` — an id-keyed delta over `Grid3dSnapshot`, never a
//! whole-snapshot capture.

use crate::diff::{Grid3dDiff, Grid3dRow, Grid3dTilesDelta};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::CreateTile, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    if payload.tile.id.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A tile id cannot be empty. / Eine Kachel-Id darf nicht leer sein.", [String::new()]);
    }
    if base.tiles.iter().any(|tile| tile.id == payload.tile.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A tile with id \"{0}\" already exists. / Eine Kachel mit der Id „{0}“ existiert bereits.", payload.tile.id), [payload.tile.id.clone()]);
    }
    if base.tiles.len() >= MAX_GRID3D_TILES {
        return protocol::MutationOutcome::fatal("mutation.limit", format!("A document holds at most {MAX_GRID3D_TILES} tiles. / Ein Dokument fasst höchstens {MAX_GRID3D_TILES} Kacheln."), [payload.tile.id.clone()]);
    }
    if !payload.tile.weight.is_finite() || payload.tile.weight <= 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Tile \"{0}\" needs a finite positive weight. / Die Kachel „{0}“ braucht ein endliches positives Gewicht.", payload.tile.id), [payload.tile.id.clone()]);
    }
    protocol::MutationOutcome::new(Grid3dDiff { tiles: Grid3dTilesDelta::insertion(Grid3dRow::insert_at(&base.tiles, &payload.tile), payload.tile.clone()), ..Default::default() })
}
