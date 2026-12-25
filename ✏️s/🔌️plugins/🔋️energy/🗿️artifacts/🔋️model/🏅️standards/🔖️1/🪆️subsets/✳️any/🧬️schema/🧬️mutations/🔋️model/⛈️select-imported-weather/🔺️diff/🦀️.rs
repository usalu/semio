//! 🔺️ Sparse diff of `SelectImportedWeather`: the source is replaced, held columns stay until their own operations, and a
//! weather link is dropped, so exactly one weather stays.

use crate::diff::{EnergyImportedWeatherDelta, EnergyLinkSlotDelta, ReferenceEnergyModelDiff as EnergyModelDiff};
use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::SelectImportedWeather, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let source = &payload.source;
    if source.source_name.trim().is_empty() || source.source_sha256.len() != 64 || source.hours == 0 || source.hours > 8784 {
        return protocol::MutationOutcome::fatal("mutation.invariant", "An imported weather file needs its name, SHA-256 and hours.", ["source"]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff { imported_weather: Some(EnergyImportedWeatherDelta::Selected { source: source.clone() }), weather_link: base.weather_link.is_some().then_some(EnergyLinkSlotDelta::Detached), ..Default::default() })
}
//#endregion 🔖️Diff
