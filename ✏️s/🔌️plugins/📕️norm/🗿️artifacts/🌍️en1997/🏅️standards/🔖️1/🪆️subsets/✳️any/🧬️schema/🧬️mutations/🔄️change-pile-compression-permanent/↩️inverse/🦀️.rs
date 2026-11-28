//! ↩️ `change-pile-compression-permanent` inverse: restores the previous `compression_permanent`.

use crate::change_pile_compression_permanent::ChangePileCompressionPermanent;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileCompressionPermanent, base: &En1997Snapshot) -> Option<crate::change_pile_compression_permanent::ChangePileCompressionPermanent> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileCompressionPermanent { id: payload.id.clone(), new_compression_permanent: row.compression_permanent }),
        None => None,
    }
}
