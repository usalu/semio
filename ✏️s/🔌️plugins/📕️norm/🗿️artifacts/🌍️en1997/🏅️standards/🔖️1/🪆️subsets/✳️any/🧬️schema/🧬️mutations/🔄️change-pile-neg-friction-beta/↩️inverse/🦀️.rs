//! ↩️ `change-pile-neg-friction-beta` inverse: restores the previous `negative_friction_beta`.

use crate::change_pile_neg_friction_beta::ChangePileNegFrictionBeta;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileNegFrictionBeta, base: &En1997Snapshot) -> Option<crate::change_pile_neg_friction_beta::ChangePileNegFrictionBeta> {
    match base.piles.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileNegFrictionBeta { id: payload.id.clone(), new_negative_friction_beta: row.negative_friction_beta }),
        None => None,
    }
}
