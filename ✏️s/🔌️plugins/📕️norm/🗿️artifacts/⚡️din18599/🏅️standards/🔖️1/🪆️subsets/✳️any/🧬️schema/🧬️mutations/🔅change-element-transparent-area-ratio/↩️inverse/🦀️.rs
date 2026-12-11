//! ↩️ Restores the previous transparent area ratio including a missing value.

use super::ChangeElementTransparentAreaRatio;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &ChangeElementTransparentAreaRatio, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeElementTransparentAreaRatio> {
    Ok(base.elements.iter().find(|row| row.id == payload.element_id).map(|row| vec![Op::from(ChangeElementTransparentAreaRatio {
        element_id: payload.element_id.clone(),
        new_transparent_area_ratio: row.transparent_area_ratio,
    })]).unwrap_or_default())
}
