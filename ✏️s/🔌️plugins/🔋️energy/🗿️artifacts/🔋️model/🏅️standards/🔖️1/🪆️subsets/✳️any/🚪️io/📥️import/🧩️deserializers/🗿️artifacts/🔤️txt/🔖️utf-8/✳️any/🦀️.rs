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

#[cfg(test)]
mod tests {
    #[test]
    fn text_carrier_imports_energyplus_idf() {
        let source = crate::bestest::model_json("600").unwrap();
        let idf = crate::export::idf::idf_from_model_json(&source).unwrap();
        let snapshot = super::deserialize_bytes(idf.as_bytes()).unwrap().value;
        assert_eq!(crate::export::idf::serialize(&snapshot).unwrap(), idf);
    }

    #[test]
    fn text_carrier_keeps_idf_discovered_after_an_unknown_first_record() {
        let baseline = crate::bestest::model_json("600").unwrap();
        let authored = crate::export::idf::idf_from_model_json(&baseline).unwrap();
        let unknown = "FutureObject,Authored name;";
        let first = super::deserialize_bytes(authored.as_bytes()).unwrap();
        let later = super::deserialize_bytes(format!("{unknown}\n{authored}").as_bytes()).unwrap();
        assert_eq!(crate::export::idf::serialize(&first.value).unwrap(), crate::export::idf::serialize(&later.value).unwrap());
        assert_eq!(later.notices[0].code.as_str(), "idf.object.unknown-type");
        assert_eq!(crate::export::report::object_of(&later.notices[0]), ("FutureObject", "Authored name"));
        assert!(matches!(super::deserialize_bytes(b"Zone,unfinished"), Err(super::ImportError::Idf(_))));
        assert!(matches!(super::deserialize_bytes(b"FutureObject,unfinished"), Err(super::ImportError::Text(_))));
    }

    #[test]
    fn text_carrier_names_the_skipped_object_of_a_refused_idf() {
        let error = super::deserialize_bytes(b"Version,25.2;UnknownObject,Named;").unwrap_err();
        assert!(error.to_string().contains("UnknownObject \"Named\""), "{error}");
    }
}
