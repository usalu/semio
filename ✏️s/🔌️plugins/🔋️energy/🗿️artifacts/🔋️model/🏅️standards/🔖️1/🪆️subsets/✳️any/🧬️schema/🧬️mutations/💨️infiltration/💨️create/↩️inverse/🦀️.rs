//! ↩️ Inverse for `CreateInfiltration` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateInfiltration, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateInfiltration> + From<crate::DeleteInfiltration>,
{
    Ok((|| {
    if base.model.infiltrations.iter().any(|item| item.id == payload.id)
        || payload.index as usize > base.model.infiltrations.len()
        || !base.model.zones.iter().any(|zone| zone.id == payload.zone_id)
        || !(base.model.schedules.constants.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.daily.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.weekly.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.annual.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.time_series.iter().any(|schedule| schedule.id == payload.schedule_id))
        || !(payload.design_flow_ach.is_finite() && payload.design_flow_ach >= 0.0)
        || !(payload.flow_per_exterior_area_m3_s_m2.is_finite() && payload.flow_per_exterior_area_m3_s_m2 >= 0.0)
        || !(payload.effective_leakage_area_m2.is_finite() && payload.effective_leakage_area_m2 >= 0.0)
        || !(payload.stack_height_m.is_finite() && payload.stack_height_m >= 0.0)
        || !(payload.constant_term_coefficient.is_finite() && payload.constant_term_coefficient >= 0.0)
        || !(payload.temperature_term_coefficient.is_finite() && payload.temperature_term_coefficient >= 0.0)
        || !(payload.velocity_term_coefficient.is_finite() && payload.velocity_term_coefficient >= 0.0)
        || !(payload.velocity_squared_term_coefficient.is_finite() && payload.velocity_squared_term_coefficient >= 0.0)
        || !(payload.discharge_coefficient.is_finite() && payload.discharge_coefficient > 0.0)
    {
        return Vec::new();
    }
    vec![vocabulary::delete_infiltration(payload.id)]

    })())
}
//#endregion 🔖️Inverse
