//! 🗂️ One import for a file of any accepted format, recognized by its content: a ZIP archive, gbXML, epJSON, the native JSON document, the native text document or IDF.

use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::notice::Noticed;
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_pack_json::Value;
use semio_framework_value::ValueRefusalKind;

/// 🚧️ The failure of the recognized Energy file format.
#[derive(Debug)]
pub enum ImportError {
    NotUtf8(std::str::Utf8Error),
    NotGbxml,
    Gbxml(TextError),
    Idf(crate::idf::IdfImportError),
    Text(TextError),
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotUtf8(error) => write!(formatter, "invalid UTF-8: {error}"),
            Self::NotGbxml => formatter.write_str("the XML root element is not gbXML"),
            Self::Idf(error) => write!(formatter, "{error}"),
            Self::Gbxml(error) | Self::Text(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for ImportError {}

fn refused(message: impl Into<String>) -> TextError {
    TextError::new(ValueRefusalKind::InvalidValue, message.into(), TextSpan::at(1, 1))
}

/// 📥️ A JSON document as epJSON when it has a `Building` group, else as the native JSON document.
pub fn deserialize_json(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, TextError> {
    let document = crate::json::parse_json_bytes(bytes).map_err(|error| refused(error.to_string()))?;
    deserialize_json_value(&document)
}

fn deserialize_json_value(document: &Value) -> Result<Noticed<EnergyModelSnapshot>, TextError> {
    if crate::epjson::is_epjson(document) {
        return crate::epjson::deserialize(document);
    }
    crate::json::deserialize_value(document).map(Noticed::plain)
}

fn deserialize_gbxml(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, ImportError> {
    crate::gbxml::deserialize_bytes(bytes).map_err(|error| match error {
        crate::gbxml::GbxmlImportError::NotGbxml => ImportError::NotGbxml,
        crate::gbxml::GbxmlImportError::Invalid(error) => ImportError::Gbxml(error),
    })
}

/// 📥️ The snapshot of a file of any accepted format with every object it skipped or approximated.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, ImportError> {
    if bytes.starts_with(b"PK") {
        return crate::zip::deserialize_bytes(bytes).map(Noticed::plain).map_err(ImportError::Text);
    }
    if crate::gbxml::is_utf16_xml_document(bytes) {
        return deserialize_gbxml(bytes);
    }
    let text = std::str::from_utf8(bytes).map_err(ImportError::NotUtf8)?;
    match text.trim_start_matches('\u{feff}').trim_start().chars().next() {
        Some('<') => deserialize_gbxml(bytes),
        Some('{') => {
            let document = crate::json::parse_json_text(text).map_err(|error| ImportError::Text(refused(error.to_string())))?;
            deserialize_json_value(&document).map_err(ImportError::Text)
        }
        _ => crate::txt::deserialize_text(bytes, text),
    }
}
