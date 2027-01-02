//! 📄️ Opening a file in the energy editor: the content decides the format, everything the import skipped or approximated is told as one notice, and a file of another kind is refused whole.

use crate::snapshot::EnergyModelSnapshot;
use semio_framework::Severity;
use semio_plugin::{MediaError, NaturalFileCodec, NaturalFileNotice, NaturalFileStream, NATURAL_FILE_PORT};
use semio_s_artifact_energy_model_import::{any::{deserialize_bytes, ImportError}, idf::IdfImportError};
use semio_ui_locale::LocalizedLabel;
use super::{CENTRAL_AIR_EXPORT_CODE, CENTRAL_AIR_EXPORT_DE, CENTRAL_AIR_EXPORT_EN};
use super::editor_commands::{FAN_EFFICIENCY_CODE, FAN_EFFICIENCY_DE, FAN_EFFICIENCY_EN, THERMOSTAT_THROTTLE_CODE, THERMOSTAT_THROTTLE_DE, THERMOSTAT_THROTTLE_EN, STALE_INPUT_CODE, STALE_INPUT_EN, STALE_INPUT_DE};

/// 🪪️ The natural file declaration: IDF is what Save writes and the format the shell routes `.idf` files by.
pub const CODEC: NaturalFileCodec = NaturalFileCodec { format_kind: "s.stdio.idf@25.2", extension: ".idf", media_type: "text/plain", binary: true };
/// 🗃️ The further files Open File takes: epJSON, gbXML and the native JSON, text and ZIP documents.
pub const OPEN_EXTENSIONS: &[&str] = &[".epjson", ".gbxml", ".xml", ".json", ".txt", ".energy", ".zip"];
/// 📏️ The largest file taken through the paged route.
pub const PAGED_MAXIMUM_BYTES: u32 = 64 * 1024 * 1024;
/// 🚫️ The declared reason for a natural IDF Save that would lose authored data.
pub const NATURAL_IDF_LOSS_CODE: &str = "energy.export.natural-idf-loss";
/// 🔑️ The fault-notice code of an import that skipped or approximated something.
pub const REPORT_CODE: &str = "energy.import.report";
/// 🪟️ The natural-file notice for omitted or approximated openings.
pub const OPENING_REPORT_CODE: &str = "energy.import.openings";
/// 🚫️ The fault-notice code of an XML file that is not gbXML.
pub const NOT_GBXML_CODE: &str = "energy.import.not-gbxml";
const NOT_ENERGY_JSON_CODE: &str = "energy.import.not-energy-json";
const MALFORMED_JSON_CODE: &str = "energy.import.malformed-json";
const INVALID_JSON_MODEL_CODE: &str = "energy.import.invalid-json-model";
const MALFORMED_GBXML_CODE: &str = "energy.import.malformed-gbxml";
const NOT_UTF8_CODE: &str = "energy.import.not-utf8";

/// 📣️ The notices this editor words, with the placeholders `count` and `objects`.
pub fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        vec![
            (NATURAL_IDF_LOSS_CODE, LocalizedLabel::native("The IDF file was not saved because it would omit or change model settings or links. Use Export model to review the IDF conversion or choose JSON.", "Die IDF-Datei wurde nicht gespeichert, weil dabei Modelleinstellungen oder Verknüpfungen verloren gehen oder geändert würden. Prüfen Sie unter Modell exportieren die IDF-Umwandlung oder wählen Sie JSON.")),
            (FAN_EFFICIENCY_CODE, LocalizedLabel::native(FAN_EFFICIENCY_EN, FAN_EFFICIENCY_DE)),
            (THERMOSTAT_THROTTLE_CODE, LocalizedLabel::native(THERMOSTAT_THROTTLE_EN, THERMOSTAT_THROTTLE_DE)),
            (STALE_INPUT_CODE, LocalizedLabel::native(STALE_INPUT_EN, STALE_INPUT_DE)),
            (REPORT_CODE, LocalizedLabel::native("Opened with {count} skipped or approximated entries: {objects}", "Geöffnet mit {count} übersprungenen oder angenäherten Einträgen: {objects}")),
            (OPENING_REPORT_CODE, LocalizedLabel::native("Opened with {count} import warnings, including {openingCount} about openings. Warnings about skipped openings: {omissionCount}. Glazed doors imported as windows: {doorConversionCount}. {objects}", "Geöffnet mit {count} Importwarnungen, davon {openingCount} zu Öffnungen. Warnungen zu übersprungenen Öffnungen: {omissionCount}. Verglaste Türen als Fenster importiert: {doorConversionCount}. {objects}")),
            (NOT_GBXML_CODE, LocalizedLabel::native("Nothing was imported: this XML file is not a gbXML building model.", "Nichts wurde importiert: Diese XML-Datei ist kein gbXML-Gebäudemodell.")),
            (NOT_ENERGY_JSON_CODE, LocalizedLabel::native("Nothing was imported: this JSON file does not declare an Energy model.", "Nichts wurde importiert: Diese JSON-Datei deklariert kein Energiemodell.")),
            (MALFORMED_JSON_CODE, LocalizedLabel::native("This JSON file could not be read. Check the syntax and remove any duplicate field names.", "Diese JSON-Datei konnte nicht gelesen werden. Prüfen Sie die Syntax und entfernen Sie doppelte Feldnamen.")),
            (INVALID_JSON_MODEL_CODE, LocalizedLabel::native("This Energy JSON model could not be opened. Check that all required fields have valid values.", "Dieses Energiemodell im JSON-Format konnte nicht geöffnet werden. Prüfen Sie, ob alle Pflichtfelder gültige Werte enthalten.")),
            (MALFORMED_GBXML_CODE, LocalizedLabel::native("The XML file could not be opened as an Energy model. Check the encoding and structure of the file.", "Die XML-Datei konnte nicht als Energiemodell geöffnet werden. Prüfen Sie die Kodierung und die Struktur der Datei.")),
            (NOT_UTF8_CODE, LocalizedLabel::native("This text file is not valid UTF-8. Save it as UTF-8 and open it again.", "Diese Textdatei ist kein gültiges UTF-8. Speichern Sie sie als UTF-8 und öffnen Sie sie erneut.")),
            (IdfImportError::NOT_UTF8_CODE, LocalizedLabel::native("The IDF file is not valid UTF-8.", "Die IDF-Datei ist kein gültiges UTF-8.")),
            (IdfImportError::MALFORMED_CODE, LocalizedLabel::native("The IDF file could not be read. Check the IDF syntax and object fields.", "Die IDF-Datei konnte nicht gelesen werden. Prüfen Sie die IDF-Syntax und die Objektfelder.")),
            (IdfImportError::UNREPRESENTABLE_CODE, LocalizedLabel::native("The IDF file contains data this model cannot represent.", "Die IDF-Datei enthält Angaben, die dieses Modell nicht darstellen kann.")),
            ("energy.export.not-utf8", LocalizedLabel::native("Nothing was exported: the written text is not UTF-8.", "Nichts wurde exportiert: Der geschriebene Text ist kein UTF-8.")),
            ("energy.export.model", LocalizedLabel::native("Nothing was exported: the model cannot be read.", "Nichts wurde exportiert: Das Modell kann nicht gelesen werden.")),
            ("energy.export.refused", LocalizedLabel::native("Nothing was exported: the file cannot be written as {format}.", "Nichts wurde exportiert: Die Datei kann nicht als {format} geschrieben werden.")),
            (CENTRAL_AIR_EXPORT_CODE, LocalizedLabel::native(CENTRAL_AIR_EXPORT_EN, CENTRAL_AIR_EXPORT_DE)),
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
    decode_with_notice(bytes).map_err(|(error, _)| error)
}

fn decode_with_notice(bytes: &[u8]) -> Result<(EnergyModelSnapshot, Option<NaturalFileNotice>), (MediaError, NaturalFileNotice)> {
    let imported = deserialize_bytes(bytes).map_err(|error| {
        let media = match &error {
            ImportError::NotGbxml => refused(NOT_GBXML_CODE),
            ImportError::NotEnergyJson => refused(NOT_ENERGY_JSON_CODE),
            ImportError::MalformedJson(error) => refused(format_args!("{MALFORMED_JSON_CODE}: {error}")),
            ImportError::InvalidJsonModel(error) => refused(format_args!("{INVALID_JSON_MODEL_CODE}: {error}")),
            _ => refused(&error),
        };
        let notice = match error {
            ImportError::NotGbxml => NaturalFileNotice::of(NOT_GBXML_CODE),
            ImportError::NotEnergyJson => NaturalFileNotice::of(NOT_ENERGY_JSON_CODE),
            ImportError::MalformedJson(_) => NaturalFileNotice::of(MALFORMED_JSON_CODE),
            ImportError::InvalidJsonModel(_) => NaturalFileNotice::of(INVALID_JSON_MODEL_CODE),
            ImportError::Gbxml(_) => NaturalFileNotice::of(MALFORMED_GBXML_CODE),
            ImportError::NotUtf8(_) => NaturalFileNotice::of(NOT_UTF8_CODE),
            ImportError::Idf(error) => NaturalFileNotice::new(error.code(), Severity::Error)
                .with("en", &error.message_en()).with("de", &error.message_de()),
            ImportError::Text(_) => NaturalFileNotice::refusal(&media),
        };
        (media, notice)
    })?;
    let notice = report_notice(&imported.notices);
    Ok((imported.value, notice))
}

/// 📣️ The notice of what an import lost: how many entries, and each with its reason in both languages for the shell to pick from.
pub fn report_notice(notices: &[semio_framework_diagnostic::notice::Notice]) -> Option<NaturalFileNotice> {
    use semio_s_artifact_energy_model_export::report::summary_in_order;
    let maximum = NaturalFileNotice::MAXIMUM_VALUE_BYTES;

    if notices.is_empty() {
        return None;
    }
    let mut omissions = 0;
    let mut door_conversions = 0;
    let mut openings = 0;
    for notice in notices {
        let priority = receipt_priority(notice);
        omissions += usize::from(priority == 0);
        door_conversions += usize::from(priority == 1);
        openings += usize::from(priority < 3);
    }
    let count = notices.len().to_string();
    let ordered = || (0..5).flat_map(|priority| notices.iter().filter(move |notice| receipt_priority(notice) == priority));
    if openings == 0 {
        return Some(NaturalFileNotice::new(REPORT_CODE, Severity::Warning).with("count", &count)
            .with("objects.en", &summary_in_order(ordered(), notices.len(), false, maximum)).with("objects.de", &summary_in_order(ordered(), notices.len(), true, maximum)));
    }
    Some(NaturalFileNotice::new(OPENING_REPORT_CODE, Severity::Warning)
        .with("count", &count)
        .with("openingCount", &openings.to_string())
        .with("omissionCount", &omissions.to_string())
        .with("doorConversionCount", &door_conversions.to_string())
        .with("objects.en", &summary_in_order(ordered(), notices.len(), false, maximum))
        .with("objects.de", &summary_in_order(ordered(), notices.len(), true, maximum)))
}

fn receipt_priority(notice: &semio_framework_diagnostic::notice::Notice) -> u8 {
    match notice.code.as_str() {
        "gbxml.opening.skipped" | "gbxml.opening.no-geometry" => 0,
        "epjson.door.unknown-construction" | "epjson.door.invalid-construction"
        | "epjson.fenestration.unknown-host" | "epjson.fenestration.unknown-glazing"
        | "epjson.fenestration.degenerate" | "epjson.fenestration.other-side" => 0,
        "gbxml.opening.door-as-window" | "epjson.fenestration.door-as-window" => 1,
        code if code.starts_with("gbxml.")
            && semio_s_artifact_energy_model_export::report::object_of(notice).0 == "Opening" => 2,
        code if code.starts_with("epjson.")
            && semio_s_artifact_energy_model_export::report::object_of(notice).0 == "FenestrationSurface:Detailed" => 2,
        "epjson.infiltration.method-unsupported" | "epjson.infiltration.invalid-rate" => 3,
        _ => 4,
    }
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
        match decode_with_notice(&self.bytes) {
            Ok((snapshot, notice)) => {
                self.notice = notice;
                Ok(Some(snapshot))
            }
            Err((error, notice)) => {
                self.notice = Some(notice);
                Err(error)
            }
        }
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }
}
