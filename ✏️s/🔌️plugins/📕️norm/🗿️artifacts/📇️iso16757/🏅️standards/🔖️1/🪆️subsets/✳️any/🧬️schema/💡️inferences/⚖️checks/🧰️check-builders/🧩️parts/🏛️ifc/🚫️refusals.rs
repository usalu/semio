//! 🚫️ Why a catalogue cannot become an IFC4 library: one code with English and German words per reason.

/// 🚧 A catalogue value that the IFC4 library cannot represent.
#[derive(Debug)]
pub enum IfcLibraryError {
    Label(String),
    ManufacturerId(String),
    ManufacturerName(String),
    ClassId(String),
    SeriesId(String),
    ProductId(String),
    ProductMembership(String),
    PropertyDefinitionId(String),
    PropertyValue(String),
    Document(String),
    IndexStopped,
    OutputLimit(String),
    StreamingState,
    StreamingOutputLimit,
    InputLimit { field: &'static str, maximum: usize },
}

/// 📢️ One refusal code with its English and German text; `{value}` and `{maximum}` stand for the parameters.
pub type IfcNotice = (&'static str, String, String);

type Words = (&'static str, &'static str, &'static str);

const VALUES: [Words; 11] = [
    ("norm.iso16757.ifc-label", "An IFC label must contain between 1 and 255 characters", "Eine IFC-Bezeichnung muss zwischen 1 und 255 Zeichen enthalten"),
    ("norm.iso16757.ifc-manufacturer-id", "The manufacturer identifier must contain between 1 and 255 characters for IFC export", "Für den IFC-Export muss die Herstellerkennung zwischen 1 und 255 Zeichen enthalten"),
    ("norm.iso16757.ifc-manufacturer-name", "The preferred manufacturer name must contain between 1 and 255 characters for IFC export", "Für den IFC-Export muss der bevorzugte Herstellername zwischen 1 und 255 Zeichen enthalten"),
    ("norm.iso16757.ifc-class-id", "Missing or duplicate catalogue class ID", "Fehlende oder doppelte Katalogklassenkennung"),
    ("norm.iso16757.ifc-series-id", "Duplicate catalogue series ID", "Doppelte Katalogserienkennung"),
    ("norm.iso16757.ifc-product-id", "Duplicate catalogue product ID", "Doppelte Katalogproduktkennung"),
    ("norm.iso16757.ifc-product-membership", "Missing class or series for catalogue product", "Fehlende Klasse oder Serie für Katalogprodukt"),
    ("norm.iso16757.ifc-property-definition-id", "Duplicate catalogue property definition ID", "Doppelte Katalogmerkmalskennung"),
    ("norm.iso16757.ifc-property-value", "Invalid or duplicate static value for an exported property", "Ungültiger oder doppelter statischer Wert eines exportierten Merkmals"),
    ("norm.iso16757.ifc-document", "Invalid, duplicate or unsupported catalogue document metadata", "Ungültige, doppelte oder nicht unterstützte Katalogdokument-Metadaten"),
    ("norm.iso16757.ifc-output-limit", "The IFC export exceeds the output byte limit", "Der IFC-Export überschreitet die Ausgabebytegrenze"),
];

const STATES: [Words; 3] = [
    ("norm.iso16757.ifc-index-stopped", "The IFC catalogue index has stopped after an error.", "Der IFC-Katalogindex wurde nach einem Fehler gestoppt."),
    ("norm.iso16757.ifc-stream-state", "The IFC byte stream is not ready for this operation.", "Der IFC-Bytestrom ist für diesen Vorgang nicht bereit."),
    ("norm.iso16757.ifc-stream-limit", "The IFC output exceeds the admitted byte limit.", "Die IFC-Ausgabe überschreitet die zugelassene Bytegrenze."),
];

const FIELDS: [Words; 19] = [
    ("norm.iso16757.ifc-limit-label", "label", "Bezeichnung"),
    ("norm.iso16757.ifc-limit-catalogue-id", "catalogue ID", "Katalogkennung"),
    ("norm.iso16757.ifc-limit-manufacturer-id", "manufacturer ID", "Herstellerkennung"),
    ("norm.iso16757.ifc-limit-manufacturer-name", "manufacturer name", "Herstellername"),
    ("norm.iso16757.ifc-limit-dictionary-id", "dictionary ID", "Wörterbuchkennung"),
    ("norm.iso16757.ifc-limit-dictionary-version", "dictionary version", "Wörterbuchversion"),
    ("norm.iso16757.ifc-limit-class-id", "class ID", "Klassenkennung"),
    ("norm.iso16757.ifc-limit-series-id", "series ID", "Serienkennung"),
    ("norm.iso16757.ifc-limit-series-class-id", "series class ID", "Klassenkennung der Serie"),
    ("norm.iso16757.ifc-limit-product-id", "product ID", "Produktkennung"),
    ("norm.iso16757.ifc-limit-product-series-id", "product series ID", "Serienkennung des Produkts"),
    ("norm.iso16757.ifc-limit-property-definition-id", "property definition ID", "Merkmalskennung"),
    ("norm.iso16757.ifc-limit-property-description", "property description", "Merkmalsbeschreibung"),
    ("norm.iso16757.ifc-limit-shared-property-id", "shared property ID", "gemeinsame Merkmalskennung"),
    ("norm.iso16757.ifc-limit-static-property-id", "static property ID", "statische Merkmalskennung"),
    ("norm.iso16757.ifc-limit-property-text", "property text", "Merkmalstext"),
    ("norm.iso16757.ifc-limit-document-id", "document ID", "Dokumentkennung"),
    ("norm.iso16757.ifc-limit-document-uri", "document URI", "Dokument-URI"),
    ("norm.iso16757.ifc-limit-document-media-type", "document media type", "Medientyp des Dokuments"),
];

fn value_notice((code, en, de): Words) -> IfcNotice {
    (code, format!("{en} ({{value}})."), format!("{de} ({{value}})."))
}

fn state_notice((code, en, de): Words) -> IfcNotice {
    (code, en.into(), de.into())
}

fn limit_notice((code, en, de): Words) -> IfcNotice {
    (code, format!("The IFC export input exceeds its byte limit ({en}, maximum {{maximum}} bytes)."), format!("Die IFC-Exporteingabe überschreitet ihre Bytegrenze ({de}, höchstens {{maximum}} Bytes)."))
}

/// 📢️ Every refusal of the IFC4 catalogue export in English and German.
pub fn ifc_notices() -> impl Iterator<Item = IfcNotice> {
    VALUES.into_iter().map(value_notice).chain(STATES.into_iter().map(state_notice)).chain(FIELDS.into_iter().map(limit_notice))
}

impl IfcLibraryError {
    /// 🪧️ The notice of this refusal and the parameter its text names.
    pub fn notice(&self) -> (IfcNotice, Option<(&'static str, String)>) {
        let (row, value) = match self {
            Self::Label(value) => (0, value),
            Self::ManufacturerId(value) => (1, value),
            Self::ManufacturerName(value) => (2, value),
            Self::ClassId(value) => (3, value),
            Self::SeriesId(value) => (4, value),
            Self::ProductId(value) => (5, value),
            Self::ProductMembership(value) => (6, value),
            Self::PropertyDefinitionId(value) => (7, value),
            Self::PropertyValue(value) => (8, value),
            Self::Document(value) => (9, value),
            Self::OutputLimit(value) => (10, value),
            Self::IndexStopped => return (state_notice(STATES[0]), None),
            Self::StreamingState => return (state_notice(STATES[1]), None),
            Self::StreamingOutputLimit => return (state_notice(STATES[2]), None),
            Self::InputLimit { field, maximum } => {
                let words = FIELDS.into_iter().find(|(_, en, _)| en == field).unwrap_or_else(|| unreachable!("IFC input field {field}"));
                return (limit_notice(words), Some(("maximum", maximum.to_string())));
            }
        };
        (value_notice(VALUES[row]), Some(("value", format!("{value:?}"))))
    }

    /// 🌐 Localized descriptions include the source value that needs correction.
    pub fn messages(&self) -> (String, String) {
        let ((_, en, de), parameter) = self.notice();
        let fill = |text: String| match &parameter { Some((name, value)) => text.replace(&format!("{{{name}}}"), value), None => text };
        (fill(en), fill(de))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_limited_field_and_code_is_listed_once() {
        let codes: std::collections::BTreeSet<_> = ifc_notices().map(|(code, _, _)| code).collect();
        assert_eq!(codes.len(), ifc_notices().count());
        for source in [include_str!("🦀️.rs"), include_str!("📋️properties.rs"), include_str!("🧭️walk.rs")] {
            for call in source.split("input_limit(").skip(1) {
                let Some((head, _)) = call.split_once(", IFC_") else { continue };
                let Some(field) = head.lines().next().and_then(|line| line.rsplit('"').nth(1)) else { continue };
                assert!(FIELDS.iter().any(|(_, en, _)| *en == field), "{field}");
            }
        }
        let error = IfcLibraryError::InputLimit { field: "class ID", maximum: 1020 };
        assert_eq!(error.messages(), ("The IFC export input exceeds its byte limit (class ID, maximum 1020 bytes).".into(), "Die IFC-Exporteingabe überschreitet ihre Bytegrenze (Klassenkennung, höchstens 1020 Bytes).".into()));
        assert_eq!(IfcLibraryError::SeriesId("a".into()).messages(), ("Duplicate catalogue series ID (\"a\").".into(), "Doppelte Katalogserienkennung (\"a\").".into()));
    }
}
