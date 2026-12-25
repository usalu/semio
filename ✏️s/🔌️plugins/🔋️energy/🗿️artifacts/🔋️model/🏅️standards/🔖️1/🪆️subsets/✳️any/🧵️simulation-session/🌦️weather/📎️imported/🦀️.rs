//! 📎️ Between the model's imported weather and the EPW extension's block, and from there to the snapshot pack a run
//! reads: the same path as the built-in Denver file.

use crate::snapshot::imported_weather::{ImportedWeather, ImportedWeatherColumns, ImportedWeatherSource, COLUMNS};
use pack::snapshot::ArtifactPack;
use semio_s_plugin_energy_epw::embedded::{EmbeddedWeather, Refusal};

/// 📥️ The model's form of a read file.
pub fn imported(weather: &EmbeddedWeather) -> ImportedWeather {
    let mut columns = ImportedWeatherColumns::default();
    for (name, data) in COLUMNS.iter().zip(&weather.columns) {
        if let Some(field) = columns.column_mut(name) {
            field.clone_from(data);
        }
    }
    let source = ImportedWeatherSource {
        source_name: weather.source_name.clone(),
        source_sha256: weather.source_sha256.clone(),
        city: weather.city.clone(),
        latitude: weather.latitude.clone(),
        longitude: weather.longitude.clone(),
        elevation: weather.elevation.clone(),
        time_zone: weather.time_zone.clone(),
        actual_dates: weather.actual_dates,
        hours: weather.hours,
        columns_sha256: weather.columns_sha256.clone(),
    };
    ImportedWeather { source, columns }
}

/// 📤️ The block of the model's weather; it is checked when read.
pub fn embedded(weather: &ImportedWeather) -> EmbeddedWeather {
    let source = &weather.source;
    EmbeddedWeather {
        source_name: source.source_name.clone(),
        source_sha256: source.source_sha256.clone(),
        city: source.city.clone(),
        latitude: source.latitude.clone(),
        longitude: source.longitude.clone(),
        elevation: source.elevation.clone(),
        time_zone: source.time_zone.clone(),
        actual_dates: source.actual_dates,
        hours: source.hours,
        columns_sha256: source.columns_sha256.clone(),
        columns: weather.columns.in_order().map(Vec::clone).to_vec(),
    }
}

/// 📦️ The snapshot pack a run of the model's weather reads.
pub fn run_pack(weather: &ImportedWeather) -> Result<Vec<u8>, Refusal> {
    Ok(embedded(weather).snapshot()?.encode_pack())
}
