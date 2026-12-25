//! 🌦️ energy ← epw — an EnergyPlus weather file becomes the model's weather input: the file is checked with the stdio epw codec and
//! the model is bound to the weather artifact that holds it. The energy model never copies weather records.
//!
//! @see https://bigladdersoftware.com/epx/docs/25-2/auxiliary-programs/energyplus-weather-file-epw-data-dictionary.html

use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText;
use semio_framework_artifact_reference::ArtifactRef;
use semio_os_kernel::{ArtifactLink, LinkPin};
use semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::decode_epw;

/// 🧭️ How many degrees the site and the weather station may differ before the import says so.
pub const SITE_TOLERANCE_DEG: f64 = 1.0;

pub fn register() {}

/// 🚧️ Why a weather input is refused, with a stable code and the reason in both languages, English first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpwImportError {
    pub code: String,
    pub en: String,
    pub de: String,
}

impl std::fmt::Display for EpwImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "[{}] {} / {}", self.code, self.en, self.de)
    }
}

impl std::error::Error for EpwImportError {}

/// 🌤️ A checked weather file bound to the model, with what the model and the file disagree on.
#[derive(Clone, Debug, PartialEq)]
pub struct WeatherImport {
    pub link: ArtifactLink,
    pub city: String,
    pub records: usize,
    pub warnings: Vec<(String, String)>,
}

/// 🔗️ The head link to the EPW artifact at `address`; only an EnergyPlus EPW artifact is weather input.
pub fn weather_link(address: &str) -> Result<ArtifactLink, EpwImportError> {
    let refusal = |code: &str, en: &str, de: &str| EpwImportError { code: code.into(), en: en.into(), de: de.into() };
    let target = ArtifactRef::parse_uri(address).map_err(|_| refusal("energy.epw.address", "Invalid EPW artifact address.", "Ungültige EPW-Artefaktadresse."))?;
    if target.dialect.artifact_kind != "s.stdio.epw" || target.dialect.standard != "energyplus" || target.dialect.subset != "*" {
        return Err(refusal("energy.epw.dialect", "Select an EPW EnergyPlus artifact.", "Ein EPW-EnergyPlus-Artefakt auswählen."));
    }
    Ok(ArtifactLink { target, pin: LinkPin::Head, role: semio_s_artifact_energy_model_mut_model_weather::WEATHER_LINK_ROLE.into() })
}

/// 📥️ Checks the weather file held by the artifact at `address` and binds it to a model at the given site.
pub fn deserialize_bytes(bytes: &[u8], address: &str, latitude_deg: f64, longitude_deg: f64) -> Result<WeatherImport, EpwImportError> {
    let link = weather_link(address)?;
    let text = std::str::from_utf8(bytes).map_err(|error| EpwImportError { code: "energy.epw.not-utf8".into(), en: format!("EPW: invalid UTF-8: {error}"), de: format!("EPW: ungültiges UTF-8: {error}") })?;
    let weather = decode_epw(text).map_err(|error| EpwImportError { code: error.code.into(), en: error.en, de: error.de })?;
    let mut warnings = Vec::new();
    for (value, site, en, de) in [(&weather.location.latitude, latitude_deg, "latitude", "Breite"), (&weather.location.longitude, longitude_deg, "longitude", "Länge")] {
        if let Ok(station) = value.trim().parse::<f64>() {
            if (station - site).abs() > SITE_TOLERANCE_DEG {
                warnings.push((format!("The weather station {en} {station}° differs from the site {en} {site}°."), format!("Die {de} der Wetterstation {station}° weicht von der {de} des Standorts {site}° ab.")));
            }
        }
    }
    Ok(WeatherImport { link, city: weather.location.city.clone(), records: weather.records.len(), warnings })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
