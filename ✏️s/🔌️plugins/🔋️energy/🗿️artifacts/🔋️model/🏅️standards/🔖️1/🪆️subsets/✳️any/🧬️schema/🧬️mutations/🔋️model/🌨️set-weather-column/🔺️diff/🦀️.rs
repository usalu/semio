//! 🔺️ Sparse diff of `SetWeatherColumn`. It always sets, also an unchanged column, so a replay in any order of whole edits
//! ends in the columns of the later edit.

use crate::diff::{EnergyImportedWeatherDelta, ReferenceEnergyModelDiff as EnergyModelDiff};
use crate as vocabulary;
use crate::snapshot::imported_weather::COLUMNS;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::SetWeatherColumn, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if !COLUMNS.contains(&payload.column.as_str()) || payload.data.len() > 64 * 1024 {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A weather column has a known name and at most 65536 bytes.", ["column"]);
    }
    if base.imported_weather.is_none() {
        return protocol::MutationOutcome::error("mutation.target-missing", "The model has no imported weather to hold a column.", ["importedWeather"]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff { imported_weather: Some(EnergyImportedWeatherDelta::Column { column: payload.column.clone(), data: payload.data.clone() }), ..Default::default() })
}
//#endregion 🔖️Diff
