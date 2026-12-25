//! ↩️ Inverse of `ClearImportedWeather`, computed from BASE: the source and every column return.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;
use crate::snapshot::imported_weather::COLUMNS;

//#region 🔖️Inverse
pub fn inverse<Op>(_payload: &super::ClearImportedWeather, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::SelectImportedWeather> + From<crate::SetWeatherColumn>,
{
    let Some(held) = base.imported_weather.as_ref() else { return Ok(Vec::new()) };
    let mut steps = vec![vocabulary::select_imported_weather(held.source.clone())];
    steps.extend(COLUMNS.iter().zip(held.columns.in_order()).map(|(name, data)| vocabulary::set_weather_column(name, data.clone())));
    Ok(steps)
}
//#endregion 🔖️Inverse
