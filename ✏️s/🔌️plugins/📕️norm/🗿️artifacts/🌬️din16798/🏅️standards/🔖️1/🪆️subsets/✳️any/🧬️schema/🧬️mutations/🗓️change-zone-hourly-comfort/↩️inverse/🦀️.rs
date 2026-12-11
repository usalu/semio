//! ↩️ `change-zone-hourly-comfort` inverse.
use crate::change_zone_hourly_comfort::ChangeZoneHourlyComfort;
use crate::clear_zone_hourly_comfort::ClearZoneHourlyComfort;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneHourlyComfort, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_hourly_comfort::ChangeZoneHourlyComfort> + From<crate::clear_zone_hourly_comfort::ClearZoneHourlyComfort> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()); };
    Ok(vec![match &row.hourly_comfort {
        Some(previous) => Op::from(ChangeZoneHourlyComfort { zone_id: payload.zone_id.clone(), new_hourly_comfort: previous.clone() }),
        None => Op::from(ClearZoneHourlyComfort { zone_id: payload.zone_id.clone() }),
    }])
}
