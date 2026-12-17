//! ↩️ `change-zone-ventilation-effectiveness` inverse.
use crate::change_zone_ventilation_effectiveness::ChangeZoneVentilationEffectiveness;
use crate::clear_zone_ventilation_effectiveness::ClearZoneVentilationEffectiveness;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneVentilationEffectiveness, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_ventilation_effectiveness::ChangeZoneVentilationEffectiveness> + From<crate::clear_zone_ventilation_effectiveness::ClearZoneVentilationEffectiveness> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()); };
    Ok(vec![match &row.ventilation_effectiveness {
        Some(previous) => Op::from(ChangeZoneVentilationEffectiveness { zone_id: payload.zone_id.clone(), new_ventilation_effectiveness: previous.clone() }),
        None => Op::from(ClearZoneVentilationEffectiveness { zone_id: payload.zone_id.clone() }),
    }])
}
