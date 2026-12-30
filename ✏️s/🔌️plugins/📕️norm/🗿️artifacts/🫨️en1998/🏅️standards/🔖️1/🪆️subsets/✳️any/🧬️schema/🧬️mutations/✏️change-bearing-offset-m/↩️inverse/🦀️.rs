//! ↩️ `change-bearing-offset-m` inverse: restores the previous `offset_displacement_m`.

use crate::change_bearing_offset_m::ChangeBearingOffsetM;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeBearingOffsetM, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_bearing_offset_m::ChangeBearingOffsetM> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeBearingOffsetM, base: &En1998Snapshot) -> Option<ChangeBearingOffsetM> {
    let r0 = base.bearings.iter().find(|row| row.id == payload.id)?;
    Some(ChangeBearingOffsetM { id: payload.id.clone(), new_offset_displacement_m: r0.offset_displacement_m })
}
