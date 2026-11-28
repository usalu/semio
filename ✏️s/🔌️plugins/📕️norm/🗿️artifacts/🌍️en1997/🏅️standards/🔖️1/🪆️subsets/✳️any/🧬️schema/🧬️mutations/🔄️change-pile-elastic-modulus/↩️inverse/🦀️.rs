//! ↩️ `change-pile-elastic-modulus` inverse: restores the previous `elastic_modulus`.

use crate::change_pile_elastic_modulus::ChangePileElasticModulus;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileElasticModulus, base: &En1997Snapshot) -> Option<crate::change_pile_elastic_modulus::ChangePileElasticModulus> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileElasticModulus { id: payload.id.clone(), new_elastic_modulus: row.elastic_modulus }),
        None => None,
    }
}
