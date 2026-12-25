//! 📎️ A person's own EPW file as the model's weather. `import-weather-file` asks for the file and then takes it page by
//! page: in one edit the model names the file and receives every column, so one undo restores the earlier weather. A
//! refused file changes nothing, and so does the file the model already holds.

use super::say;
use crate::model_weather_mutations::{select_imported_weather, set_weather_column};
use crate::mutations::EnergyModelMutation;
use crate::session::weather_imported::{embedded, imported};
use crate::snapshot::imported_weather::{ImportedWeather, COLUMNS};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework::kernel::{Effect, RequestId, UiDirtyScope};
use semio_framework::Severity;
use pack::snapshot::ArtifactPack;
use semio_plugin::{DslValue, Emit, FileActionSpec, HistoryView, MediaError, NaturalFileNotice, NaturalFileStream, NATURAL_FILE_PORT};
use semio_s_plugin_energy_epw::embedded::{Reader, Refusal, MAXIMUM_SOURCE_BYTES};
use semio_ui_locale::Locale;

/// 🪪️ The verb that asks for the file and takes its bytes.
pub const IMPORT_ACTION_ID: &str = crate::editor_commands::IMPORT_WEATHER_FILE_ACTION_ID;
/// 📎️ The extensions of an EnergyPlus weather file.
pub const ACCEPT: &str = ".epw";
/// 🧷️ The media type the file is declared with.
pub const MEDIA_TYPE: &str = "text/plain";
/// 📎️ The declaration of the file the action reads.
pub const FILE_ACTION: FileActionSpec = FileActionSpec { action: IMPORT_ACTION_ID, accept: ACCEPT, media_type: MEDIA_TYPE, maximum_bytes: MAXIMUM_SOURCE_BYTES as u32 };
/// 🧱️ An import is refused when it would bring the document above this; the shell saves at most 8 MiB.
pub const MAXIMUM_DOCUMENT_BYTES: usize = 6 * 1024 * 1024;
/// 🧾️ The estimated history bytes of one operation that carries no weather.
pub const HISTORY_OPERATION_BYTES: usize = 500;
/// 🗓️ The estimated history bytes of one earlier weather import.
pub const HISTORY_IMPORT_BYTES: usize = 80 * 1024;
/// ✅️ The notice of a finished import, with the placeholders `hours` and `station`.
pub const IMPORTED_NOTICE: &str = "energy.weather.imported";
/// 💤️ The notice of a file the model already holds.
pub const UNCHANGED_NOTICE: &str = "energy.weather.unchanged";

/// 🧮️ What the document's history is estimated to take: it is not readable by size, so every operation and every earlier
/// import is counted. Undone edits count, because they stay in the file.
pub fn history_bytes(history: &HistoryView) -> usize {
    history.commands.iter().filter(|row| row.edit_id.is_some()).map(|row| row.op_count * HISTORY_OPERATION_BYTES + if row.op_lines.iter().any(|line| line.contains("set-weather-column")) { HISTORY_IMPORT_BYTES } else { 0 }).sum()
}

/// 📂️ Opens the file choice; the history estimate travels with it to the reader.
pub fn open_emit<M, C>(history: &HistoryView) -> Emit<M, C> {
    let args = semio_framework::dsl_value!({ "historyBytes": history_bytes(history).to_string() });
    let effect = Effect::RequestFileOpen { req: RequestId(0x656e_7770), accept: ACCEPT.into(), read_as: None, import_action: IMPORT_ACTION_ID.into(), args: Some(args), multiple: false, max_file_bytes: Some(FILE_ACTION.maximum_bytes) };
    Emit { ui_scope: UiDirtyScope::None, ..Emit::effect(effect) }
}

fn refused(refusal: &Refusal) -> MediaError {
    MediaError::Payload(NATURAL_FILE_PORT.to_string(), refusal.code().to_string())
}

fn refusal_notice(refusal: &Refusal) -> NaturalFileNotice {
    NaturalFileNotice::new(refusal.code(), Severity::Error).with("detail.en", &refusal.en()).with("detail.de", &refusal.de())
}

/// ✍️ The operations of one import: the source first, then every column.
pub fn import_mutations(weather: &ImportedWeather) -> Vec<EnergyModelMutation> {
    let mut mutations = vec![select_imported_weather(weather.source.clone())];
    mutations.extend(COLUMNS.iter().zip(weather.columns.in_order()).map(|(name, data)| set_weather_column(name, data.clone())));
    mutations
}

/// 🚦️ Whether a document of `document_bytes` may take an edit of `edit_bytes`: the history keeps the operations, and the
/// content grows by as much when the model holds no weather yet.
pub fn fits(document_bytes: usize, edit_bytes: usize, holds_weather: bool) -> bool {
    document_bytes + edit_bytes + if holds_weather { 0 } else { edit_bytes } <= MAXIMUM_DOCUMENT_BYTES
}

/// 🌊️ Reads one EPW file in chunks and ends in the edit that makes it the model's weather.
pub struct WeatherStream {
    reader: Option<Reader>,
    held: Option<String>,
    document_bytes: usize,
    notice: Option<NaturalFileNotice>,
}

/// 🌱️ The reader for one file, opened for `snapshot`; `args` carry the file's name and the history estimate.
pub fn stream(snapshot: &EnergyModelSnapshot, args: Option<&DslValue>) -> Box<dyn NaturalFileStream<Vec<EnergyModelMutation>>> {
    let text = |key: &str| args.and_then(|args| args.get(key)).and_then(DslValue::as_str);
    let history: usize = text("historyBytes").and_then(|bytes| bytes.parse().ok()).unwrap_or(0);
    Box::new(WeatherStream {
        reader: Some(Reader::new(text("fileName").unwrap_or("weather.epw"))),
        held: snapshot.imported_weather.as_ref().map(|weather| weather.source.source_sha256.clone()),
        document_bytes: snapshot.encode_pack().len() + history,
        notice: None,
    })
}

impl NaturalFileStream<Vec<EnergyModelMutation>> for WeatherStream {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        let Some(reader) = self.reader.as_mut() else { return Err(refused(&Refusal::NoRecords)) };
        reader.push(chunk).map_err(|refusal| {
            self.notice = Some(refusal_notice(&refusal));
            refused(&refusal)
        })
    }

    fn finish(&mut self) -> Result<Option<Vec<EnergyModelMutation>>, MediaError> {
        let Some(reader) = self.reader.take() else { return Err(refused(&Refusal::NoRecords)) };
        let mut fail = |refusal: Refusal| {
            self.notice = Some(refusal_notice(&refusal));
            refused(&refusal)
        };
        let weather = imported(&reader.finish().map_err(&mut fail)?);
        if self.held.as_deref() == Some(weather.source.source_sha256.as_str()) {
            self.notice = Some(NaturalFileNotice::new(UNCHANGED_NOTICE, Severity::Error));
            return Ok(Some(Vec::new()));
        }
        let mutations = import_mutations(&weather);
        let mut edit_bytes = 0;
        for mutation in &mutations {
            edit_bytes += <EnergyModelMutation as protocol::OpBinary>::encode_op(mutation).map_err(|_| fail(Refusal::Damaged))?.len();
        }
        if !fits(self.document_bytes, edit_bytes, self.held.is_some()) {
            return Err(fail(Refusal::NoRoom));
        }
        self.notice = Some(NaturalFileNotice::new(IMPORTED_NOTICE, Severity::Info).with("hours", &weather.source.hours.to_string()).with("station", &weather.source.city));
        Ok(Some(mutations))
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }
}

fn number(value: f64, locale: Locale) -> String {
    let text = format!("{value:.1}");
    if locale == Locale::De { text.replace('.', ",") } else { text }
}

/// 💬️ Station, period, coordinates, outdoor temperatures and file name, for the top of the simulation window.
pub fn headline_lines(weather: &ImportedWeather, locale: Locale) -> Result<Vec<String>, Refusal> {
    let source = &weather.source;
    let headline = embedded(weather).headline()?;
    let (first, last, hours) = (headline.first_month_day, headline.last_month_day, source.hours);
    Ok(vec![
        format!("{}: {}", say(locale, "Station", "Station"), source.city),
        match locale {
            Locale::De => format!("Zeitraum: {}.{}. bis {}.{}., {hours} Stunden", first.1, first.0, last.1, last.0),
            _ => format!("Period: {:02}-{:02} to {:02}-{:02}, {hours} hours", first.0, first.1, last.0, last.1),
        },
        format!("{}: {}, {} · {} m · UTC {}", say(locale, "Coordinates", "Koordinaten"), source.latitude, source.longitude, source.elevation, source.time_zone),
        format!("{}: {} °C · {} {} °C · {} {} °C", say(locale, "Mean outdoor temperature", "Mittlere Außentemperatur"), number(headline.mean_dry_bulb_c, locale), say(locale, "min", "Min."), number(headline.minimum_dry_bulb_c, locale), say(locale, "max", "Max."), number(headline.maximum_dry_bulb_c, locale)),
        format!("{}: {}", say(locale, "Weather file", "Wetterdatei"), source.source_name),
    ])
}

/// 📤️ What an export in a format without weather data (epJSON, IDF) tells the person.
pub fn export_note(source_name: &str, locale: Locale) -> String {
    match locale {
        Locale::De => format!("Das importierte Wetter ist nicht in dieser Datei. {source_name} dort erneut importieren."),
        _ => format!("The imported weather is not in this file. Import {source_name} again there."),
    }
}

/// ↩️ The label of the button beside the stored weather.
pub fn undo_label(locale: Locale) -> &'static str {
    say(locale, "Undo import", "Import rückgängig")
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
