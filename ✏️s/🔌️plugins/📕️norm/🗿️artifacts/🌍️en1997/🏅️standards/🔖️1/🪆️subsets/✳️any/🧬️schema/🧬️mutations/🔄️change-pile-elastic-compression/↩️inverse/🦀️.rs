//! ↩️ `change-pile-elastic-compression` inverse: restores the previous `elastic_compression`.

use crate::change_pile_elastic_compression::ChangePileElasticCompression;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileElasticCompression, base: &En1997Snapshot) -> Option<crate::change_pile_elastic_compression::ChangePileElasticCompression> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileElasticCompression { id: payload.id.clone(), new_elastic_compression: row.elastic_compression }),
        None => None,
    }
}
