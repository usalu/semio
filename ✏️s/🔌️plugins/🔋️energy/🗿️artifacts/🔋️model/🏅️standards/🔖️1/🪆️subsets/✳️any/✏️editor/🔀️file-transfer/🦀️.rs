//! 📤️ The export commands of the energy model editor: the model written as IDF, epJSON, JSON, TXT or ZIP and the run results as CSV
//! or XLSX. Files are read back by Open File (`natural_file`). Every refusal and every note is told in the reader's language.

use crate::editor_commands::refusal;
use crate::editor_results::indexed::{EnergyResultSource, IndexedEnergyResults};
use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::kernel::{Effect, MEDIA_EXPORT_BASE64_ENCODING};
use semio_plugin::{Fault, Locale};
use semio_s_artifact_energy_model_export as export;

fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::De => de,
    }
}

/// 📣️ One notice carrying every note of a transfer in the reader's language, or none when there is nothing to say.
pub fn notice(title: &str, notes: &[String]) -> Option<Effect> {
    (!notes.is_empty()).then(|| {
        let shown = notes.iter().take(10).cloned().collect::<Vec<_>>().join("; ");
        let more = notes.len().saturating_sub(10);
        let tail = if more == 0 { String::new() } else { format!(" (+{more})") };
        Effect::Notify { message: format!("{title}: {shown}{tail}") }
    })
}

fn file_stem(name: &str) -> String {
    let stem: String = name.chars().map(|letter| if letter.is_alphanumeric() || letter == '-' || letter == '_' { letter } else { '-' }).collect();
    let stem = stem.trim_matches('-');
    if stem.is_empty() { "energy-model".to_string() } else { stem.to_string() }
}

fn text_download(filename: String, mime_type: &str, bytes: Vec<u8>) -> Result<Effect, Fault> {
    let data = String::from_utf8(bytes).map_err(|error| refusal("energy.export.not-utf8", format!("The written text is not UTF-8: {error}"), format!("Der geschriebene Text ist kein UTF-8: {error}")))?;
    Ok(Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data, encoding: None })
}

fn binary_download(filename: String, mime_type: &str, bytes: &[u8]) -> Effect {
    Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data: semio_framework_io_base64::base64_standard_encode(bytes), encoding: Some(MEDIA_EXPORT_BASE64_ENCODING.into()) }
}

/// 📝️ What an EnergyPlus format does not keep of this model.
fn energyplus_notes(snapshot: &EnergyModelSnapshot, locale: Locale) -> Result<Vec<String>, Fault> {
    let model = <crate::model::Model as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(&snapshot.model))
        .map_err(|error| refusal("energy.export.model", format!("The model cannot be read: {error}"), format!("Das Modell kann nicht gelesen werden: {error}")))?;
    let (_, diagnostics) = export::epjson::encode_model_with_diagnostics(&model);
    let mut notes: Vec<String> = diagnostics.iter().map(|notice| export::report::line(notice, locale == Locale::De)).collect();
    if snapshot.weather_link.get().is_some() {
        notes.push(say(locale, "the weather link is not part of the file", "die Wetterverknüpfung ist nicht Teil der Datei").into());
    }
    Ok(notes)
}

/// 📤️ The effects that hand the model to the user as a file of `format`; without a reader there is no note.
pub fn export_model(snapshot: &EnergyModelSnapshot, name: &str, format: &str, locale: Option<Locale>) -> Result<Vec<Effect>, Fault> {
    let stem = file_stem(name);
    let written = |error: &dyn std::fmt::Display| refusal("energy.export.refused", format!("The model cannot be written as {format}: {error}"), format!("Das Modell kann nicht als {format} geschrieben werden: {error}")).with_param("format", format);
    let mut notes = Vec::new();
    let download = match format {
        "idf" => {
            notes = locale.map(|locale| energyplus_notes(snapshot, locale)).transpose()?.unwrap_or_default();
            text_download(format!("{stem}.idf"), "text/plain", export::idf::serialize_bytes(snapshot).map_err(|error| written(&error))?)?
        }
        "epjson" => {
            notes = locale.map(|locale| energyplus_notes(snapshot, locale)).transpose()?.unwrap_or_default();
            text_download(format!("{stem}.epjson"), "application/json", export::epjson::serialize_bytes(snapshot).map_err(|error| written(&error))?)?
        }
        "json" => text_download(format!("{stem}.json"), "application/json", export::json::serialize_bytes(snapshot).map_err(|error| written(&error))?)?,
        "txt" => text_download(format!("{stem}.energy"), "text/plain", export::txt::serialize_bytes(snapshot).map_err(|error| written(&error))?)?,
        "zip" => binary_download(format!("{stem}.zip"), "application/zip", &export::zip::serialize_bytes(snapshot).map_err(|error| written(&error))?),
        _ => return Err(refusal("energy.export.format", format!("Unknown model format '{format}'"), format!("Unbekanntes Modellformat „{format}“")).with_param("format", format)),
    };
    let told = locale.and_then(|locale| notice(say(locale, "Not kept in the file", "Nicht in der Datei enthalten"), &notes));
    Ok(std::iter::once(download).chain(told).collect())
}

/// 📤️ The effects that hand the per-surface results of the current run to the user as a file of `format`.
pub fn export_results<S: EnergyResultSource>(results: Option<&IndexedEnergyResults<S>>, surface_name: &dyn Fn(u32) -> String, name: &str, format: &str, locale: Option<Locale>) -> Result<Vec<Effect>, Fault> {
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
    let written = |error: &dyn std::fmt::Display| refusal("energy.export.refused", format!("The results cannot be written as {format}: {error}"), format!("Die Ergebnisse können nicht als {format} geschrieben werden: {error}")).with_param("format", format);
    let download = match format {
        "csv" => text_download(format!("{stem}-surfaces.csv"), "text/csv", export::csv_results::serialize_tables(&tables).map_err(|error| written(&error.message))?.bytes)?,
        "xlsx" => binary_download(format!("{stem}-surfaces.xlsx"), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", &export::xlsx_results::serialize_tables(&tables).map_err(|error| written(&error.message))?.bytes),
        _ => return Err(refusal("energy.export.format", format!("Unknown result format '{format}'"), format!("Unbekanntes Ergebnisformat „{format}“")).with_param("format", format)),
    };
    let note = locale.map(|locale| Effect::Notify { message: say(locale, "The file holds the surface results of the current run only, not the zone, meter or time series tables", "Die Datei enthält nur die Flächenergebnisse des aktuellen Laufs, nicht die Zonen-, Zähler- oder Zeitreihentabellen").to_string() });
    Ok(std::iter::once(download).chain(note).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
