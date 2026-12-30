//! ↩️ `change-isolation-system-offset-m` inverse: restores the previous `offset_displacement_m`.

use crate::change_isolation_system_offset_m::ChangeIsolationSystemOffsetM;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeIsolationSystemOffsetM, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_isolation_system_offset_m::ChangeIsolationSystemOffsetM> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeIsolationSystemOffsetM, base: &En1998Snapshot) -> Option<ChangeIsolationSystemOffsetM> {
    let r0 = base.isolation_systems.iter().find(|row| row.id == payload.id)?;
    Some(ChangeIsolationSystemOffsetM { id: payload.id.clone(), new_offset_displacement_m: r0.offset_displacement_m })
}
