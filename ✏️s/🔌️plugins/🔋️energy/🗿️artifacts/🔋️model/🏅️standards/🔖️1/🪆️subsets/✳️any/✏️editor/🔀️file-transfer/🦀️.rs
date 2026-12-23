//! 🔀️ The file commands of the energy model editor: the model written as IDF, epJSON, JSON, TXT or ZIP, the run results as CSV or XLSX,
//! and a model file read back as a whole-document load. Every refusal and every note is English first and German second.

use crate::editor_results::indexed::{EnergyResultSource, IndexedEnergyResults};
use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::kernel::{Effect, RequestId, MEDIA_EXPORT_BASE64_ENCODING};
use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_s_artifact_energy_model_export as export;
use semio_s_artifact_energy_model_import as import;

/// 📂️ The file name extensions the import command takes.
pub const IMPORT_ACCEPT: &str = ".idf,.epjson,.json,.txt,.energy,.zip,.epw,.ifc";
/// 🧱️ The largest file the import command takes: the retained command budget less the base64 growth.
pub const IMPORT_MAXIMUM_BYTES: u64 = 180_000;
/// 🆔️ The request id of the import file dialog.
pub const IMPORT_REQUEST: RequestId = RequestId(0x656e_6964);

fn refusal(code: &str, en: impl std::fmt::Display, de: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), format!("{en} / {de}"))
}

/// 📣️ One notice carrying every note of a transfer in both languages, or none when there is nothing to say.
pub fn notice(title_en: &str, title_de: &str, notes: &[String]) -> Option<Effect> {
    (!notes.is_empty()).then(|| {
        let shown = notes.iter().take(10).cloned().collect::<Vec<_>>().join("; ");
        let more = notes.len().saturating_sub(10);
        let tail = if more == 0 { String::new() } else { format!(" (+{more})") };
        Effect::Notify { message: format!("{title_en} / {title_de}: {shown}{tail}") }
    })
}

fn file_stem(name: &str) -> String {
    let stem: String = name.chars().map(|letter| if letter.is_alphanumeric() || letter == '-' || letter == '_' { letter } else { '-' }).collect();
    let stem = stem.trim_matches('-');
    if stem.is_empty() { "energy-model".to_string() } else { stem.to_string() }
}

fn text_download(filename: String, mime_type: &str, bytes: Vec<u8>) -> Result<Effect, Fault> {
    let data = String::from_utf8(bytes).map_err(|error| refusal("energy.export.not-utf8", "The written text is not UTF-8", format!("Der geschriebene Text ist kein UTF-8: {error}")))?;
    Ok(Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data, encoding: None })
}

fn binary_download(filename: String, mime_type: &str, bytes: &[u8]) -> Effect {
    Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data: semio_framework_io_base64::base64_standard_encode(bytes), encoding: Some(MEDIA_EXPORT_BASE64_ENCODING.into()) }
}

/// 📝️ What an EnergyPlus format does not keep of this model.
fn energyplus_notes(snapshot: &EnergyModelSnapshot) -> Result<Vec<String>, Fault> {
    let model = <crate::model::Model as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(&snapshot.model))
        .map_err(|error| refusal("energy.export.model", format!("The model cannot be read: {error}"), format!("Das Modell kann nicht gelesen werden: {error}")))?;
    let (_, diagnostics) = export::epjson::encode_model_with_diagnostics(&model);
    let mut notes: Vec<String> = diagnostics.iter().map(|diagnostic| format!("{} ({})", diagnostic.message, diagnostic.subject)).collect();
    if snapshot.weather_link.get().is_some() {
        notes.push("the weather link is not part of the file / die Wetterverknüpfung ist nicht Teil der Datei".into());
    }
    Ok(notes)
}

/// 📤️ The effects that hand the model to the user as a file of `format`.
pub fn export_model(snapshot: &EnergyModelSnapshot, name: &str, format: &str) -> Result<Vec<Effect>, Fault> {
    let stem = file_stem(name);
    let written = |error: &dyn std::fmt::Display| refusal("energy.export.refused", format!("The model cannot be written as {format}: {error}"), format!("Das Modell kann nicht als {format} geschrieben werden: {error}"));
    let mut notes = Vec::new();
    let download = match format {
        "idf" => {
            notes = energyplus_notes(snapshot)?;
            text_download(format!("{stem}.idf"), "text/plain", export::idf::serialize_bytes(snapshot).map_err(|error| written(&error))?)?
        }
        "epjson" => {
            notes = energyplus_notes(snapshot)?;
            text_download(format!("{stem}.epjson"), "application/json", export::epjson::serialize_bytes(snapshot).map_err(|error| written(&error))?)?
        }
        "json" => text_download(format!("{stem}.json"), "application/json", export::json::serialize_bytes(snapshot).map_err(|error| written(&error))?)?,
        "txt" => text_download(format!("{stem}.energy"), "text/plain", export::txt::serialize_bytes(snapshot).map_err(|error| written(&error))?)?,
        "zip" => binary_download(format!("{stem}.zip"), "application/zip", &export::zip::serialize_bytes(snapshot).map_err(|error| written(&error))?),
        _ => return Err(refusal("energy.export.format", format!("Unknown model format '{format}'"), format!("Unbekanntes Modellformat „{format}“"))),
    };
    Ok(std::iter::once(download).chain(notice("Not kept in the file", "Nicht in der Datei enthalten", &notes)).collect())
}

/// 📤️ The effects that hand the per-surface results of the current run to the user as a file of `format`.
pub fn export_results<S: EnergyResultSource>(results: Option<&IndexedEnergyResults<S>>, surface_name: &dyn Fn(u32) -> String, name: &str, format: &str) -> Result<Vec<Effect>, Fault> {
    let results = results.ok_or_else(|| refusal("energy.export.no-run", "There are no simulation results yet. Run the simulation first.", "Es gibt noch keine Simulationsergebnisse. Zuerst die Simulation ausführen."))?;
    let rows: Vec<export::results_tables::SurfaceRow> = results
        .rows()
        .map(|(id, [conduction_loss, conduction_gain, solar_transmitted, solar_absorbed])| export::results_tables::SurfaceRow {
            id,
            name: surface_name(id),
            conduction_loss_kwh: f64::from(conduction_loss),
            conduction_gain_kwh: f64::from(conduction_gain),
            solar_transmitted_kwh: f64::from(solar_transmitted),
            solar_absorbed_kwh: f64::from(solar_absorbed),
        })
        .collect();
    let tables = [export::results_tables::surface_table(&rows)];
    let stem = file_stem(name);
    let written = |error: &dyn std::fmt::Display| refusal("energy.export.refused", format!("The results cannot be written as {format}: {error}"), format!("Die Ergebnisse können nicht als {format} geschrieben werden: {error}"));
    let download = match format {
        "csv" => text_download(format!("{stem}-surfaces.csv"), "text/csv", export::csv_results::serialize_tables(&tables).map_err(|error| written(&error.message))?.bytes)?,
        "xlsx" => binary_download(format!("{stem}-surfaces.xlsx"), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", &export::xlsx_results::serialize_tables(&tables).map_err(|error| written(&error.message))?.bytes),
        _ => return Err(refusal("energy.export.format", format!("Unknown result format '{format}'"), format!("Unbekanntes Ergebnisformat „{format}“"))),
    };
    let note = "The file holds the surface results of the current run only, not the zone, meter or time series tables / Die Datei enthält nur die Flächenergebnisse des aktuellen Laufs, nicht die Zonen-, Zähler- oder Zeitreihentabellen".to_string();
    Ok(vec![download, Effect::Notify { message: note }])
}

/// 📂️ The file dialog of the import command.
pub fn request_import() -> Effect {
    Effect::RequestFileOpen { req: IMPORT_REQUEST, accept: IMPORT_ACCEPT.into(), read_as: Some("dataUrl".into()), import_action: crate::editor_commands::IMPORT_MODEL_ACTION_ID.into(), args: None, multiple: false, max_file_bytes: Some(IMPORT_MAXIMUM_BYTES) }
}

/// 📥️ The bytes of a file the dialog read as a data URL.
pub fn payload_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let encoded = payload.split_once(";base64,").map_or(payload, |(_, data)| data);
    semio_framework_io_base64::base64_standard_decode(encoded).map_err(|_| refusal("energy.import.payload", "The file could not be read", "Die Datei konnte nicht gelesen werden"))
}

/// 📥️ The model a file named `name` holds, with everything the reader could not keep.
pub fn read_model(name: &str, bytes: &[u8]) -> Result<(EnergyModelSnapshot, Vec<String>), Fault> {
    let extension = name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    let unreadable = |error: &dyn std::fmt::Display| refusal("energy.import.unreadable", format!("{name} cannot be read: {error}"), format!("{name} kann nicht gelesen werden: {error}"));
    let epjson = || -> Result<(EnergyModelSnapshot, Vec<String>), Fault> {
        let read = import::epjson::import_bytes(bytes).map_err(|error| unreadable(&error))?;
        let notes = read.diagnostics.iter().map(|diagnostic| format!("{} ({})", diagnostic.message, diagnostic.subject)).collect();
        Ok((EnergyModelSnapshot::from_model(&read.model).map_err(|error| unreadable(&error))?, notes))
    };
    match extension.as_str() {
        "idf" => Ok((import::idf::deserialize_bytes(bytes).map_err(|error| refusal(error.code(), error.message_en(), error.message_de()))?, Vec::new())),
        "epjson" => epjson(),
        "json" => match import::json::deserialize_bytes(bytes) {
            Ok(snapshot) => Ok((snapshot, Vec::new())),
            Err(native) => {
                if String::from_utf8_lossy(bytes).contains("\"Version\"") { epjson() } else { Err(unreadable(&native)) }
            }
        },
        "txt" | "energy" => Ok((import::txt::deserialize_bytes(bytes).map_err(|error| unreadable(&error))?, Vec::new())),
        "zip" => Ok((import::zip::deserialize_bytes(bytes).map_err(|error| unreadable(&error))?, Vec::new())),
        "epw" => Err(refusal("energy.import.weather", "An EPW file is weather input, not a model. Open it as a weather artifact and use 'Select weather artifact' with its address.", "Eine EPW-Datei ist Wettereingabe, kein Modell. Als Wetterartefakt öffnen und mit dessen Adresse „Wetterartefakt auswählen“ verwenden.")),
        "ifc" => Err(refusal("energy.import.ifc", "Open the IFC file as a BIM model and export its energy model.", "Die IFC-Datei als BIM-Modell öffnen und daraus das Energiemodell exportieren.")),
        _ => Err(refusal("energy.import.format", format!("{name} is not an energy model format"), format!("{name} ist kein Format für Energiemodelle"))),
    }
}

/// 📥️ The effects that replace the document with the model in `payload`, a data URL or base64 of the file `name`.
pub fn import_model(payload: &str, name: &str) -> Result<Vec<Effect>, Fault> {
    let (snapshot, notes) = read_model(name, &payload_bytes(payload)?)?;
    let pack = <EnergyModelSnapshot as pack::snapshot::ArtifactPack>::encode_pack_with(&snapshot, &Default::default())
        .map_err(|error| refusal("energy.import.pack", format!("The model cannot be stored: {error}"), format!("Das Modell kann nicht gespeichert werden: {error}")))?;
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("model", crate::snapshot::ENERGY_MODEL_DOCUMENT_SCHEMA));
    let load = Effect::LoadDocument { pack, spr };
    Ok(std::iter::once(load).chain(notice("Not kept from the file", "Aus der Datei nicht übernommen", &notes)).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
