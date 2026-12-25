//! 🏗️ energy ← ifc — IFC 2x3 and IFC4 building models, composed from the BIM IFC importer and the BIM energy export.
//! What neither side can carry is listed in the returned notes.

use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::bilingual;
use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::{import_ifc2x3, import_ifc4};
use semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::export::energy::export_energy;
use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;

pub fn register() {}

/// 🚧️ Why an IFC file does not become an energy model, with a stable code and the reason in both languages, English first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IfcImportError {
    pub code: &'static str,
    pub en: String,
    pub de: String,
}

impl std::fmt::Display for IfcImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "[{}] {} / {}", self.code, self.en, self.de)
    }
}

impl std::error::Error for IfcImportError {}

/// 🏢️ The energy model of a building model, with every element or property that did not make it.
#[derive(Debug)]
pub struct IfcImport {
    pub snapshot: EnergyModelSnapshot,
    pub notes: Vec<String>,
}

fn refusal(code: &'static str, detail: String) -> IfcImportError {
    IfcImportError { code, en: format!("IFC: {detail}"), de: format!("IFC: die Datei ergibt kein Energiemodell: {detail}") }
}

/// 📥️ Reads IFC bytes, choosing the schema named by the file header.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<IfcImport, IfcImportError> {
    let header = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).to_ascii_uppercase();
    let (building, mut notes) = if header.contains("'IFC2X3") {
        import_ifc2x3(bytes)
    } else if header.contains("'IFC4") {
        import_ifc4(bytes)
    } else {
        return Err(refusal("energy.ifc.schema", "the header names neither IFC2X3 nor IFC4".into()));
    }
    .map_err(|detail| refusal("energy.ifc.unreadable", detail))?;
    let (text, energy_notes) = export_energy(&building).map_err(|detail| refusal("energy.ifc.no-energy-model", detail))?;
    notes.extend(energy_notes.iter().map(bilingual));
    let snapshot = <EnergyModelSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).map_err(|error| refusal("energy.ifc.unrepresentable", error.to_string()))?;
    Ok(IfcImport { snapshot, notes })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
