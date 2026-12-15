//! 🔺️ Sparse diff builder for `ChangeTileLabel` — one id-keyed patch of the tile's `label`.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dTilePatch, Wfc3dTilesDelta, Wfc3dTilesModification};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::ChangeTileLabel, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if tile.label == payload.label {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Tile \"{}\" already carries that label.", payload.id));
    }
    protocol::MutationOutcome::new(Wfc3dDiff { tiles: Wfc3dTilesDelta { modified: vec![Wfc3dTilesModification { id: tile.id.clone(), patch: Wfc3dTilePatch { label: Some(Wfc3dOptionalText { value: payload.label.clone() }), ..Default::default() } }], ..Default::default() }, ..Default::default() })
}
