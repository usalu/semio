//! ↩️ `change-construction-state` inverse.

use crate::change_construction_state::ChangeConstructionState;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(_payload: &ChangeConstructionState, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_construction_state::ChangeConstructionState> {
    Ok((|| {
    vec![Op::from(ChangeConstructionState { new_construction_state: base.construction_state })]

    })())
}
