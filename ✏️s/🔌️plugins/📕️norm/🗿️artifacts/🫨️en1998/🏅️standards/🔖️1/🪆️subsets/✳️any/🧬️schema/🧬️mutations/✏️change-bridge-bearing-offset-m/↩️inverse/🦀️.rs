//! ↩️ `change-bridge-bearing-offset-m` inverse: restores the previous `bearing_offset_displacement_m`.

use crate::change_bridge_bearing_offset_m::ChangeBridgeBearingOffsetM;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeBridgeBearingOffsetM, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_bridge_bearing_offset_m::ChangeBridgeBearingOffsetM> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeBridgeBearingOffsetM, base: &En1998Snapshot) -> Option<ChangeBridgeBearingOffsetM> {
    let r0 = base.bridges.iter().find(|row| row.id == payload.id)?;
    Some(ChangeBridgeBearingOffsetM { id: payload.id.clone(), new_bearing_offset_displacement_m: r0.bearing_offset_displacement_m })
}
