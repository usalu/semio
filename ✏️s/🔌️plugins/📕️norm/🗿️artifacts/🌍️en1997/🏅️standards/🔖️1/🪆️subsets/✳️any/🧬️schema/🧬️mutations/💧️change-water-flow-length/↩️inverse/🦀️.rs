//! ↩️ `change-water-flow-length` inverse: restores the previous `flow_length`.

use crate::change_water_flow_length::ChangeWaterFlowLength;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWaterFlowLength, base: &En1997Snapshot) -> Option<crate::change_water_flow_length::ChangeWaterFlowLength> {
    match base.layer_waters.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWaterFlowLength { id: payload.id.clone(), new_flow_length: row.flow_length }),
        None => None,
    }
}
