//! ↩️ Inverse of `SelectImportedWeather`, computed from BASE: the earlier source or link returns, else the model names none.
//! The column operations of the same edit restore the earlier columns before this runs.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(_payload: &super::SelectImportedWeather, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::SelectImportedWeather> + From<crate::ClearImportedWeather> + From<crate::BindWeatherFile>,
{
    Ok(match (&base.imported_weather, &base.weather_link) {
        (Some(held), _) => vec![vocabulary::select_imported_weather(held.source.clone())],
        (None, Some(link)) => vec![vocabulary::bind_weather_file(link.clone())],
        (None, None) => vec![vocabulary::clear_imported_weather()],
    })
}
//#endregion 🔖️Inverse
