//! 🔺️ Sparse diff of `ClearImportedWeather`.

use crate::diff::{EnergyImportedWeatherDelta, ReferenceEnergyModelDiff as EnergyModelDiff};
use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(_payload: &super::ClearImportedWeather, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.imported_weather.is_none() {
        return protocol::MutationOutcome::error("mutation.target-missing", "The model names no imported weather file.", ["importedWeather"]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff { imported_weather: Some(EnergyImportedWeatherDelta::Cleared), ..Default::default() })
}
//#endregion 🔖️Diff
