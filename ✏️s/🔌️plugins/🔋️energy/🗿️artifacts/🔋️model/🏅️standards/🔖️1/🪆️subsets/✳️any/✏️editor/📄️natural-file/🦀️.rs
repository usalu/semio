//! 📄️ Opening a file in the energy editor: the content decides the format, everything the import skipped or approximated is told as one notice, and a file of another kind is refused whole.

use crate::snapshot::EnergyModelSnapshot;
use semio_framework::Severity;
use semio_plugin::{MediaError, NaturalFileCodec, NaturalFileNotice, NaturalFileStream, NATURAL_FILE_PORT};
use semio_ui_locale::LocalizedLabel;

/// 🪪️ The natural file declaration: IDF is what Save writes and the format the shell routes `.idf` files by.
pub const CODEC: NaturalFileCodec = NaturalFileCodec { format_kind: "s.stdio.idf@25.2", extension: ".idf", media_type: "text/plain", binary: true };
/// 🗃️ The further files Open File takes: epJSON, gbXML and the native JSON, text and ZIP documents.
pub const OPEN_EXTENSIONS: &[&str] = &[".epjson", ".gbxml", ".xml", ".json", ".txt", ".energy", ".zip"];
/// 📏️ The largest file taken through the paged route.
pub const PAGED_MAXIMUM_BYTES: u32 = 64 * 1024 * 1024;
/// 🔑️ The fault-notice code of an import that skipped or approximated something.
pub const REPORT_CODE: &str = "energy.import.report";
/// 🚫️ The fault-notice code of an XML file that is not gbXML.
pub const NOT_GBXML_CODE: &str = "energy.import.not-gbxml";

/// 📣️ The notices this editor words, with the placeholders `count` and `objects`.
pub fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        vec![
            (REPORT_CODE, LocalizedLabel::native("Opened with {count} skipped or approximated entries: {objects}", "Geöffnet mit {count} übersprungenen oder angenäherten Einträgen: {objects}")),
            (NOT_GBXML_CODE, LocalizedLabel::native("Nothing was imported: this XML file is not a gbXML building model.", "Nichts wurde importiert: Diese XML-Datei ist kein gbXML-Gebäudemodell.")),
            ("energy.export.not-utf8", LocalizedLabel::native("Nothing was exported: the written text is not UTF-8.", "Nichts wurde exportiert: Der geschriebene Text ist kein UTF-8.")),
            ("energy.export.model", LocalizedLabel::native("Nothing was exported: the model cannot be read.", "Nichts wurde exportiert: Das Modell kann nicht gelesen werden.")),
            ("energy.export.refused", LocalizedLabel::native("Nothing was exported: the file cannot be written as {format}.", "Nichts wurde exportiert: Die Datei kann nicht als {format} geschrieben werden.")),
            ("energy.export.no-run", LocalizedLabel::native("There are no simulation results yet. Run the simulation first.", "Es gibt noch keine Simulationsergebnisse. Zuerst die Simulation ausführen.")),
            ("energy.export.format", LocalizedLabel::native("Unknown file format: {format}.", "Unbekanntes Dateiformat: {format}.")),
        ]
    });
    NOTICES.as_slice()
}

fn refused(message: impl std::fmt::Display) -> MediaError {
    MediaError::Payload(NATURAL_FILE_PORT.to_string(), message.to_string())
}

/// 📥️ The snapshot of a file of any accepted format with the notice of what it lost.
pub fn decode(bytes: &[u8]) -> Result<(EnergyModelSnapshot, Option<NaturalFileNotice>), MediaError> {
    if let Ok(text) = std::str::from_utf8(bytes) {
        if text.trim_start_matches('\u{feff}').trim_start().starts_with('<') && !semio_s_artifact_energy_model_import::gbxml::is_gbxml(text) {
            return Err(refused(NOT_GBXML_CODE));
        }
    }
    let imported = semio_s_artifact_energy_model_import::any::deserialize_bytes(bytes).map_err(refused)?;
    let notice = report_notice(&imported.notices);
    Ok((imported.value, notice))
}

/// 📣️ The notice of what an import lost: how many entries, and each with its reason in both languages for the shell to pick from.
pub fn report_notice(notices: &[semio_framework_diagnostic::notice::Notice]) -> Option<NaturalFileNotice> {
    use semio_s_artifact_energy_model_export::report::summary;
    (!notices.is_empty()).then(|| NaturalFileNotice::new(REPORT_CODE, Severity::Warning).with("count", &notices.len().to_string()).with("objects.en", &summary(notices, false)).with("objects.de", &summary(notices, true)))
}

/// 🌊️ The natural decoder: it takes the file in chunks and decodes it after the last one.
#[derive(Default)]
pub struct ImportStream {
    bytes: Vec<u8>,
    notice: Option<NaturalFileNotice>,
}

/// 🌱️ A fresh decoder for one file.
pub fn stream() -> Box<dyn NaturalFileStream<EnergyModelSnapshot>> {
    Box::<ImportStream>::default()
}

impl NaturalFileStream<EnergyModelSnapshot> for ImportStream {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        self.bytes.extend_from_slice(chunk);
        Ok(())
    }

    fn finish(&mut self) -> Result<Option<EnergyModelSnapshot>, MediaError> {
        match decode(&self.bytes) {
            Ok((snapshot, notice)) => {
                self.notice = notice;
                Ok(Some(snapshot))
            }
            Err(error) => {
                self.notice = Some(NaturalFileNotice::refusal(&error));
                Err(error)
            }
        }
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }
}
