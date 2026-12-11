//! ↩️ `change-zone-fan-schedule` inverse.

use crate::change_zone_fan_schedule::ChangeZoneFanSchedule;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneFanSchedule, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_fan_schedule::ChangeZoneFanSchedule> {
    Ok(base.zones.iter().find(|row| row.id == payload.zone_id).map(|row| vec![Op::from(ChangeZoneFanSchedule { zone_id: payload.zone_id.clone(), new_fan_schedule: row.fan_schedule.clone() })]).unwrap_or_default())
}
