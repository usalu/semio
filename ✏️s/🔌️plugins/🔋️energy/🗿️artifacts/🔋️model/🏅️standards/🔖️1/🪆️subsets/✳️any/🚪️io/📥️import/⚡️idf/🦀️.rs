//! 📩️ EnergyPlus 25.2 IDF import through the native epJSON physical-model decoder. Object types and fields the model does not carry are noticed, not refused.

use crate::export::report::{line, summary, to_json};
use semio_framework_diagnostic::notice::Noticed;

/// 🧬️ Parses official IDD field positions and decodes the model; the diagnostics name everything skipped or approximated.
pub fn import_bytes(bytes: &[u8]) -> Result<crate::epjson::EpJsonImport, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| format!("IDF: invalid UTF-8: {error}"))?;
    import_records(&crate::export::idf::parse_records(text)?)
}

fn import_records(records: &[crate::export::idf::IdfRecord]) -> Result<crate::epjson::EpJsonImport, String> {
    let converted = crate::export::idf::records_to_epjson(records, crate::export::idf::DICTIONARY)?;
    let mut notices = converted.notices;
    let mut import = crate::epjson::decode_model(&converted.value).map_err(|error| if notices.is_empty() { error } else { format!("{error} ({})", notices.iter().map(|notice| line(notice, false)).collect::<Vec<_>>().join("; ")) })?;
    notices.append(&mut import.diagnostics);
    import.diagnostics = notices;
    Ok(import)
}

/// 🚧️ Why an IDF cannot open as an energy model, with the reason in both languages (English first, no default language). The details keep their own wording verbatim inside the localized frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdfImportError {
    NotUtf8(String),
    Malformed(String),
    Unrepresentable(String),
}

impl IdfImportError {
    pub const NOT_UTF8_CODE: &str = "energy.idf.not-utf8";
    pub const MALFORMED_CODE: &str = "energy.idf.malformed";
    pub const UNREPRESENTABLE_CODE: &str = "energy.idf.unrepresentable";

    /// 🔑️ The stable fault code of the refusal.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotUtf8(_) => Self::NOT_UTF8_CODE,
            Self::Malformed(_) => Self::MALFORMED_CODE,
            Self::Unrepresentable(_) => Self::UNREPRESENTABLE_CODE,
        }
    }

    /// 🇬🇧 The refusal in English.
    pub fn message_en(&self) -> String {
        match self {
            Self::NotUtf8(detail) => format!("IDF: invalid UTF-8: {detail}"),
            Self::Malformed(detail) => format!("IDF: {detail}"),
            Self::Unrepresentable(detail) => format!("IDF: the model cannot represent this file: {detail}"),
        }
    }

    /// 🇩🇪 The refusal in German.
    pub fn message_de(&self) -> String {
        match self {
            Self::NotUtf8(detail) => format!("IDF: ungültiges UTF-8: {detail}"),
            Self::Malformed(detail) => format!("IDF: ungültige Eingabe: {detail}"),
            Self::Unrepresentable(detail) => format!("IDF: das Modell kann diese Datei nicht darstellen: {detail}"),
        }
    }
}

impl std::fmt::Display for IdfImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "[{}] {} / {}", self.code(), self.message_en(), self.message_de())
    }
}

impl std::error::Error for IdfImportError {}

/// 📦️ Imports a snapshot with every object the model skipped or approximated.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<crate::snapshot::EnergyModelSnapshot>, IdfImportError> {
    let text = std::str::from_utf8(bytes).map_err(|error| IdfImportError::NotUtf8(error.to_string()))?;
    deserialize_text(text)
}

pub(crate) fn deserialize_text(text: &str) -> Result<Noticed<crate::snapshot::EnergyModelSnapshot>, IdfImportError> {
    deserialize_records(&crate::export::idf::parse_records(text).map_err(IdfImportError::Malformed)?)
}

pub(crate) fn deserialize_records(records: &[crate::export::idf::IdfRecord]) -> Result<Noticed<crate::snapshot::EnergyModelSnapshot>, IdfImportError> {
    let import = import_records(records).map_err(IdfImportError::Malformed)?;
    let value = crate::snapshot::EnergyModelSnapshot::from_model(&import.model).map_err(|error| IdfImportError::Unrepresentable(format!("{error} ({})", summary(&import.diagnostics, false))))?;
    Ok(Noticed { value, notices: import.diagnostics })
}

/// 🌉️ Positional IDF to native model JSON plus the notices as a JSON array.
pub fn model_json_from_idf(idf: &str) -> Result<(String, String), String> {
    let import = import_bytes(idf.as_bytes())?;
    let notices = semio_framework_pack_json::Value::Array(import.diagnostics.iter().map(to_json).collect());
    Ok((semio_framework_pack_json::to_json_string(&import.model), semio_framework_pack_json::to_string(&notices)))
}
