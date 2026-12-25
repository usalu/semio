//! 🛰️ What the EPW artifact a link resolves to says about its station, outside a run.

use pack::snapshot::ArtifactPack;
use semio_s_artifact_stdio_epw::EpwSnapshot;
use semio_s_plugin_energy_epw::WeatherSummary;

/// 📈️ The summary of the native snapshot pack a link read answers; `None` for bytes that are no usable weather file.
pub fn station_summary(pack: &[u8]) -> Option<WeatherSummary> {
    let snapshot = EpwSnapshot::decode_pack(pack).ok()?;
    let weather = semio_s_plugin_energy_epw::from_snapshot(&snapshot).ok()?;
    semio_s_plugin_energy_epw::summarize(&weather)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
