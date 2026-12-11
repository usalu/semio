//! ↩️ `change-zone-local-thermal-comfort` inverse.
use crate::change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort;
use crate::clear_zone_local_thermal_comfort::ClearZoneLocalThermalComfort;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneLocalThermalComfort, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort> + From<crate::clear_zone_local_thermal_comfort::ClearZoneLocalThermalComfort> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()); };
    Ok(vec![match &row.local_thermal_comfort {
        Some(previous) => Op::from(ChangeZoneLocalThermalComfort { zone_id: payload.zone_id.clone(), new_local_thermal_comfort: previous.clone() }),
        None => Op::from(ClearZoneLocalThermalComfort { zone_id: payload.zone_id.clone() }),
    }])
}
