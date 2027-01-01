//! 🏋️ Energy text ingress admits native DSL and EnergyPlus IDF through their typed importers.
use crate::any::ImportError;
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::notice::Noticed;

pub fn register() {}

/// 🧾️ Reads a native text model or an EnergyPlus IDF document.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, ImportError> {
    let text = std::str::from_utf8(bytes).map_err(ImportError::NotUtf8)?;
    deserialize_text(text)
}

/// 📑️ Routes UTF-8 text by recognizing IDF object headings even when the file ends mid-record.
pub(crate) fn deserialize_text(text: &str) -> Result<Noticed<EnergyModelSnapshot>, ImportError> {
    match <EnergyModelSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
        Ok(snapshot) => Ok(Noticed::plain(snapshot)),
        Err(dsl_error) => {
            let known = |kind: &str| crate::export::idf::DICTIONARY.iter().any(|object| object.kind.eq_ignore_ascii_case(kind));
            let heading = text.trim_start_matches('\u{feff}').lines()
                .filter_map(|line| line.split('!').next().map(str::trim))
                .find(|line| !line.is_empty())
                .and_then(|line| line.split_once([',', ';']));
            if heading.is_some_and(|(kind, _)| known(kind.trim())) {
                return crate::idf::deserialize_text(text).map_err(ImportError::Idf);
            }
            if let Ok(records) = crate::export::idf::parse_records(text) {
                if records.iter().any(|record| known(&record.kind)) {
                    return crate::idf::deserialize_records(&records).map_err(ImportError::Idf);
                }
            }
            Err(ImportError::Text(dsl_error))
        }
    }
}
