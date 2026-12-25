//! ↩️ Inverse of `SetWeatherColumn`, computed from BASE.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::SetWeatherColumn, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::SetWeatherColumn>,
{
    let held = base.imported_weather.as_ref().and_then(|weather| weather.columns.clone().column_mut(&payload.column).map(std::mem::take));
    Ok(held.map(|data| vocabulary::set_weather_column(&payload.column, data)).into_iter().collect())
}
//#endregion 🔖️Inverse
