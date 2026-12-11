//! ↩️ `clear-zone-hourly-comfort` inverse.
use crate::change_zone_hourly_comfort::ChangeZoneHourlyComfort;
use crate::clear_zone_hourly_comfort::ClearZoneHourlyComfort;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ClearZoneHourlyComfort, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_hourly_comfort::ChangeZoneHourlyComfort> + From<crate::clear_zone_hourly_comfort::ClearZoneHourlyComfort> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()); };
    Ok(row.hourly_comfort.iter().map(|previous| Op::from(ChangeZoneHourlyComfort { zone_id: payload.zone_id.clone(), new_hourly_comfort: previous.clone() })).collect())
}
