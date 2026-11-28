//! ↩️ `insert-placement` inverse: removes the inserted row again.

use crate::insert_placement::InsertPlacement;
use crate::remove_placement::RemovePlacement;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &InsertPlacement, base: &En1997Snapshot) -> Option<crate::remove_placement::RemovePlacement> {
    previous(payload, base).map(|restore| Some(restore)).unwrap_or_default()
}

fn previous(payload: &InsertPlacement, base: &En1997Snapshot) -> Option<RemovePlacement> {
    let index = payload.index;
    Some(RemovePlacement { index })
}
