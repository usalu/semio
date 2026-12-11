//! ↩️ `clear-zone-local-thermal-comfort` inverse.
use crate::change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort;
use crate::clear_zone_local_thermal_comfort::ClearZoneLocalThermalComfort;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ClearZoneLocalThermalComfort, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort> + From<crate::clear_zone_local_thermal_comfort::ClearZoneLocalThermalComfort> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()); };
    Ok(row.local_thermal_comfort.iter().map(|previous| Op::from(ChangeZoneLocalThermalComfort { zone_id: payload.zone_id.clone(), new_local_thermal_comfort: previous.clone() })).collect())
}
