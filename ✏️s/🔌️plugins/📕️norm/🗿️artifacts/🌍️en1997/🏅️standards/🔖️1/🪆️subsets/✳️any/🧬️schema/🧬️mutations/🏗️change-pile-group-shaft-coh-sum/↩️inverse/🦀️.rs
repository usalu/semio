//! ↩️ `change-pile-group-shaft-coh-sum` inverse: restores the previous `shaft_cohesion_sum`.

use crate::change_pile_group_shaft_coh_sum::ChangePileGroupShaftCohSum;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangePileGroupShaftCohSum, base: &En1997Snapshot) -> Option<crate::change_pile_group_shaft_coh_sum::ChangePileGroupShaftCohSum> {
    match base.pile_groups.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangePileGroupShaftCohSum { id: payload.id.clone(), new_shaft_cohesion_sum: row.shaft_cohesion_sum }),
        None => None,
    }
}
