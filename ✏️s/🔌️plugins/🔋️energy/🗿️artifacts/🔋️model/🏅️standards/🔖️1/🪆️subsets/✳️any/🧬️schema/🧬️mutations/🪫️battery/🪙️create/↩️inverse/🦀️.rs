//! ↩️ Inverse for `CreateBattery` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::CreateBattery, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::CreateBattery> + From<crate::DeleteBattery>,
{
    Ok((|| {
    if base.model.battery_storage.iter().any(|item| item.id == payload.id) || payload.index as usize > base.model.battery_storage.len()
        || !(payload.capacity_kwh.is_finite() && payload.capacity_kwh > 0.0)
        || !(payload.max_charge_w.is_finite() && payload.max_charge_w > 0.0)
        || !(payload.max_discharge_w.is_finite() && payload.max_discharge_w > 0.0)
        || !(payload.round_trip_efficiency > 0.0 && payload.round_trip_efficiency <= 1.0)
    {
        return Vec::new();
    }
    vec![vocabulary::delete_battery(payload.id)]

    })())
}
//#endregion 🔖️Inverse
