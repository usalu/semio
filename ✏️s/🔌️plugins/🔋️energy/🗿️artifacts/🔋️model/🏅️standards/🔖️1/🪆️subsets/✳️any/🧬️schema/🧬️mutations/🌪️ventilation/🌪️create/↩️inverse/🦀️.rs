//! ↩️ Inverse for `CreateMechanicalVentilation` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateMechanicalVentilation, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateMechanicalVentilation> + From<crate::DeleteMechanicalVentilation>,
{
    Ok((|| {
    if base.model.mechanical_ventilations.iter().any(|item| item.id == payload.id)
        || payload.index as usize > base.model.mechanical_ventilations.len()
        || !base.model.zones.iter().any(|zone| zone.id == payload.zone_id)
        || !(base.model.schedules.constants.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.daily.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.weekly.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.annual.iter().any(|schedule| schedule.id == payload.schedule_id)
            || base.model.schedules.time_series.iter().any(|schedule| schedule.id == payload.schedule_id))
        || !(payload.design_flow_m3_s.is_finite() && payload.design_flow_m3_s >= 0.0)
        || !(payload.fan_total_efficiency > 0.0 && payload.fan_total_efficiency <= 1.0)
        || !(payload.fan_delta_pressure_pa.is_finite() && payload.fan_delta_pressure_pa >= 0.0)
    {
        return Vec::new();
    }
    vec![vocabulary::delete_mechanical_ventilation(payload.id)]

    })())
}
//#endregion 🔖️Inverse
