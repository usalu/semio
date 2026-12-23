//! 🔺️ Sparse diff builder for `RestrictCell`; the stored tile list is sorted and free of duplicates.

use crate::diff::{skipped_cell, Grid3dDiff, Grid3dRestrictedDelta, Grid3dRestrictedModification, Grid3dRestrictedPatch, Grid3dRow};
use crate::schema::snapshot::*;

pub fn diff(payload: &super::RestrictCell, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let mut row = payload.restricted.clone();
    row.tile_ids.sort();
    row.tile_ids.dedup();
    let key = cell_key(row.x, row.y, row.z);
    if !cell_in_grid(base, row.x, row.y, row.z) {
        return skipped_cell(key.clone(), &format!("Cell {key} is outside the grid."), &format!("Die Zelle {key} liegt außerhalb des Rasters."));
    }
    if row.tile_ids.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Cell {key} needs at least one allowed tile. / Die Zelle {key} braucht mindestens eine erlaubte Kachel."), [key]);
    }
    let named = row.tile_ids.len();
    row.tile_ids.retain(|id| tile_index(base, id).is_some());
    if row.tile_ids.is_empty() {
        return skipped_cell(key.clone(), &format!("Cell {key} allows only unknown tiles."), &format!("Die Zelle {key} erlaubt nur unbekannte Kacheln."));
    }
    if masked_index(base, row.x, row.y, row.z).is_some() {
        return skipped_cell(key.clone(), &format!("Cell {key} is masked out and cannot be restricted."), &format!("Die Zelle {key} ist ausgeblendet und kann nicht eingeschränkt werden."));
    }
    if pinned_index(base, row.x, row.y, row.z).is_some_and(|index| !row.tile_ids.contains(&base.pinned[index].tile_id)) {
        return skipped_cell(key.clone(), &format!("Cell {key} is pinned to a tile these exclude; unpin it first."), &format!("Die Zelle {key} ist an eine Kachel angeheftet, die hier ausgeschlossen wird; zuerst die Anheftung lösen."));
    }
    let gone = named - row.tile_ids.len();
    let partial = (gone > 0).then(|| protocol::MutationMessage::warning("mutation.partial", format!("{gone} of {named} tiles skipped: they do not exist. / {gone} von {named} Kacheln übersprungen: sie existieren nicht.")).at([key.clone()]));
    let outcome = match restricted_index(base, row.x, row.y, row.z) {
        Some(index) if base.restricted[index] == row => protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Cell {key} already allows exactly those tiles. / Die Zelle {key} erlaubt bereits genau diese Kacheln.")),
        Some(_) => protocol::MutationOutcome::new(Grid3dDiff { restricted: Grid3dRestrictedDelta { modified: vec![Grid3dRestrictedModification { id: key, patch: Grid3dRestrictedPatch { tile_ids: Some(row.tile_ids) } }], ..Default::default() }, ..Default::default() }),
        None => protocol::MutationOutcome::new(Grid3dDiff { restricted: Grid3dRestrictedDelta::insertion(Grid3dRow::insert_at(&base.restricted, &row), row), ..Default::default() }),
    };
    outcome.absorb_messages(partial)
}
