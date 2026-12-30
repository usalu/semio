//! ↩️ `change-zone-local-air-temperature-c` inverse.
use crate::change_zone_local_air_temperature_c::ChangeZoneLocalAirTemperatureC;
use crate::clear_zone_local_air_temperature_c::ClearZoneLocalAirTemperatureC;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneLocalAirTemperatureC, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_local_air_temperature_c::ChangeZoneLocalAirTemperatureC> + From<crate::clear_zone_local_air_temperature_c::ClearZoneLocalAirTemperatureC> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()); };
    Ok(vec![match &row.local_air_temperature_c {
        Some(previous) => Op::from(ChangeZoneLocalAirTemperatureC { zone_id: payload.zone_id.clone(), new_local_air_temperature_c: previous.clone() }),
        None => Op::from(ClearZoneLocalAirTemperatureC { zone_id: payload.zone_id.clone() }),
    }])
}
