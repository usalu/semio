//! 📤️ The export commands of the energy model editor: the model written as IDF, epJSON, JSON, TXT or ZIP and the run results as CSV
//! or XLSX. Files are read back by Open File (`natural_file`). Every refusal and every note is told in the reader's language.

use semio_plugin::kernel::{Effect, MEDIA_EXPORT_BASE64_ENCODING};
use semio_plugin::{Fault, Locale};
use semio_s_artifact_energy_model_editor_commands as editor_commands;
use editor_commands::refusal;
use semio_s_artifact_energy_model_editor_results::indexed::{EnergyResultSource, IndexedEnergyResults};
use semio_s_artifact_energy_model_export as export;
use semio_s_artifact_energy_model_session as session;
use semio_s_artifact_energy_model_snapshot as snapshot;
use semio_s_plugin_energy_engine_model as model;
use snapshot::EnergyModelSnapshot;

#[path = "🌧️weather.rs"]
pub mod weather;

#[path = "../📄️natural-file/🦀️.rs"]
pub mod natural_file;

const CENTRAL_AIR_EXPORT_CODE: &str = "energy.export.central-air";
const CENTRAL_AIR_EXPORT_EN: &str = "EnergyPlus {format} cannot preserve the central-air design. In Export model, choose JSON.";
const CENTRAL_AIR_EXPORT_DE: &str = "EnergyPlus {format} kann die zentrale Lüftungsauslegung nicht erhalten. Unter Modell exportieren JSON auswählen.";

fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::De => de,
    }
}

/// 📣️ One notice carrying every note of a transfer in the reader's language, or none when there is nothing to say.
pub fn notice(title: &str, notes: &[String]) -> Option<Effect> {
    notice_limited(title, notes.len(), notes.iter().cloned())
}

fn notice_limited(title: &str, count: usize, notes: impl Iterator<Item = String>) -> Option<Effect> {
    (count != 0).then(|| {
        let shown = notes.take(10).collect::<Vec<_>>().join("; ");
        let more = count.saturating_sub(10);
        let tail = if more == 0 { String::new() } else { format!(" (+{more})") };
        Effect::Notify { message: format!("{title}: {shown}{tail}") }
    })
}

/// 🗂️ Bounds a download basename and leaves room for the format suffix on supported file systems.
pub fn file_stem(name: &str) -> String {
    let mut stem = String::new();
    for letter in name.chars().take(128) {
        let letter = if letter.is_alphanumeric() || matches!(letter, '-' | '_') { letter } else { '-' };
        if stem.len() + letter.len_utf8() > 240 { break; }
        stem.push(letter);
    }
    let stem = stem.trim_matches('-');
    if stem.is_empty() { return "energy-model".into(); }
    let upper = stem.to_ascii_uppercase();
    let port = upper.strip_prefix("COM").or_else(|| upper.strip_prefix("LPT"));
    let reserved_port = port.is_some_and(|suffix| {
        let mut digits = suffix.chars();
        matches!((digits.next(), digits.next()), (Some('1'..='9' | '¹' | '²' | '³'), None))
    });
    if reserved_port || matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        format!("energy-{stem}")
    } else {
        stem.to_owned()
    }
}

fn text_download(filename: String, mime_type: &str, bytes: Vec<u8>) -> Result<Effect, Fault> {
    let data = String::from_utf8(bytes).map_err(|error| refusal("energy.export.not-utf8", format!("The written text is not UTF-8: {error}"), format!("Der geschriebene Text ist kein UTF-8: {error}")))?;
    Ok(Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data, encoding: None })
}

fn binary_download(filename: String, mime_type: &str, bytes: &[u8]) -> Effect {
    Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data: semio_framework_io_base64::base64_standard_encode(bytes), encoding: Some(MEDIA_EXPORT_BASE64_ENCODING.into()) }
}

/// 📝️ Formats the notices emitted by the same codec that wrote the download.
fn energyplus_notice(snapshot: &EnergyModelSnapshot, diagnostics: &[semio_framework_diagnostic::notice::Notice], locale: Option<Locale>) -> Option<Effect> {
    let locale = locale?;
    let weather = snapshot.weather_link.get().is_some();
    let notes = diagnostics.iter().map(|notice| export::report::line(notice, locale == Locale::De)).chain(
        weather.then_some(()).into_iter().map(|_| say(locale, "the weather link is not part of the file", "die Wetterverknüpfung ist nicht Teil der Datei").to_owned()));
    notice_limited(say(locale, "Not kept in the file", "Nicht in der Datei enthalten"), diagnostics.len() + usize::from(weather), notes)
}

const PREVIEW_MAX_RINGS: usize = 1024;
const PREVIEW_MAX_VERTICES: usize = 4096;
const PREVIEW_MAX_OUTPUT: usize = 512 * 1024;
const PREVIEW_PAGE_BYTES: usize = 4096;
const PREVIEW_STEP_BYTES: usize = 2048;

struct PreviewWriter<'a> { output: &'a mut String, limit: usize }
impl std::fmt::Write for PreviewWriter<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        if text.len() > self.limit.saturating_sub(self.output.len()) { return Err(std::fmt::Error); }
        self.output.push_str(text);
        Ok(())
    }
}

/// 🖼️ Resumable elevation projection over a retained model snapshot.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct ModelPreview {
    phase: u8,
    ring: usize,
    vertex: usize,
    vertices: usize,
    bounds: Option<[f64; 4]>,
    svg: String,
    output_bytes: usize,
    paid_source: Option<usize>,
}

impl ModelPreview {
    /// ⏱️ Advances at most the specified number of geometry or output steps.
    pub(crate) fn advance(&mut self, snapshot: &EnergyModelSnapshot, budget: usize) -> Result<bool, &'static str> {
        use std::fmt::Write;
        let model = snapshot.model.read();
        let windows_start = model.surfaces.len();
        let doors_start = windows_start.checked_add(model.fenestrations.len()).ok_or("preview geometry exceeds its limit")?;
        let shades_start = doors_start.checked_add(model.doors.len()).ok_or("preview geometry exceeds its limit")?;
        let total = shades_start.checked_add(model.shading_surfaces.len()).ok_or("preview geometry exceeds its limit")?;
        if total > PREVIEW_MAX_RINGS { return Err("preview geometry exceeds its limit"); }
        for _ in 0..budget {
            let before = self.svg.len();
            if self.phase == 2 { return Ok(true); }
            if self.ring == total {
                if self.phase == 0 {
                    let [left, top, right, bottom] = self.bounds.unwrap_or([0.0, 0.0, 1.0, 1.0]);
                    let side = (right - left).max(bottom - top).max(0.01) * 1.1;
                    let (x, y) = ((left + right - side) / 2.0, (top + bottom - side) / 2.0);
                    let limit = if self.paid_source.is_some() { self.svg.capacity().min(before + PREVIEW_STEP_BYTES - std::mem::size_of::<Self>() - std::mem::size_of::<bool>()) } else { usize::MAX };
                    write!(PreviewWriter { output: &mut self.svg, limit }, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" viewBox=\"{x} {y} {side} {side}\"><g fill=\"none\" stroke=\"#34465b\" stroke-width=\"{}\" stroke-linejoin=\"round\">", side / 256.0).map_err(|_| "preview serialization failed")?;
                    self.phase = 1;
                    self.ring = 0;
                } else {
                    self.svg.push_str("</g></svg>");
                    self.phase = 2;
                }
                self.output_bytes += self.svg.len() - before;
                if self.output_bytes > PREVIEW_MAX_OUTPUT { return Err("preview output exceeds its limit"); }
                continue;
            }
            let ring = if self.ring < windows_start {
                &model.surfaces[self.ring].vertices_m
            } else if self.ring < doors_start {
                &model.fenestrations[self.ring - windows_start].vertices_m
            } else if self.ring < shades_start {
                &model.doors[self.ring - doors_start].vertices_m
            } else {
                &model.shading_surfaces[self.ring - shades_start].vertices_m
            };
            if self.vertex == 0 {
                if self.phase == 0 {
                    if ring.len() > PREVIEW_MAX_VERTICES - self.vertices { return Err("preview geometry exceeds its limit"); }
                    self.vertices += ring.len();
                } else if ring.len() >= 2 {
                    self.svg.push_str("<polygon points=\"");
                }
            }
            if self.vertex < ring.len() {
                let point = ring[self.vertex];
                if self.phase == 0 {
                    if point.iter().any(|coordinate| !coordinate.is_finite() || coordinate.abs() > 1_000_000.0) { return Err("preview geometry has an invalid coordinate"); }
                    let (x, y) = (point[0], -point[2]);
                    if ring.len() >= 2 { self.bounds = Some(match self.bounds { Some([left, top, right, bottom]) => [left.min(x), top.min(y), right.max(x), bottom.max(y)], None => [x, y, x, y] }); }
                } else if ring.len() >= 2 {
                    if self.vertex != 0 { self.svg.push(' '); }
                    let limit = if self.paid_source.is_some() { self.svg.capacity().min(before + PREVIEW_STEP_BYTES - std::mem::size_of::<Self>() - std::mem::size_of::<bool>()) } else { usize::MAX };
                    write!(PreviewWriter { output: &mut self.svg, limit }, "{},{}", point[0], -point[2]).map_err(|_| "preview serialization failed")?;
                }
                self.vertex += 1;
            } else {
                if self.phase == 1 && ring.len() >= 2 { self.svg.push_str("\"/>"); }
                self.ring += 1;
                self.vertex = 0;
            }
            self.output_bytes += self.svg.len() - before;
            if self.output_bytes > PREVIEW_MAX_OUTPUT { return Err("preview output exceeds its limit"); }
        }
        Ok(self.phase == 2)
    }

    /// 🎟️ Advances one original-source turn only after its output capacity and copy are admitted.
    pub fn advance_paid(&mut self, snapshot: &EnergyModelSnapshot, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
        let source = snapshot as *const EnergyModelSnapshot as usize;
        if self.paid_source.is_some_and(|original| original != source) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "energy preview source changed").into()); }
        if self.phase == 2 { return Ok(true); }
        if cx.should_yield() || cx.is_cancelled() || self.page_ready() { return Ok(false); }
        if self.svg.capacity() == 0 {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<usize>>(), capacity_bytes: PREVIEW_PAGE_BYTES, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) { return Ok(false); }
            self.svg.try_reserve_exact(PREVIEW_PAGE_BYTES).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "energy preview page allocation refused"))?;
            self.paid_source = Some(source);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: self.svg.capacity(), ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        let demand = RetirementDemand { copy_bytes: PREVIEW_STEP_BYTES, depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        let before = self.svg.len();
        let complete = self.advance(snapshot, 1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: self.svg.len() - before + std::mem::size_of::<Self>() + std::mem::size_of::<bool>(), ..Default::default() })?;
        cx.consume_fuel(1);
        complete.map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message).into())
    }

    /// 📄️ A full or final page can be transferred without copying its backing.
    pub fn page_ready(&self) -> bool {
        !self.svg.is_empty() && (self.phase == 2 || self.svg.len() > PREVIEW_PAGE_BYTES - PREVIEW_STEP_BYTES)
    }

    /// 📤️ Transfers one admitted page to its publication owner.
    pub fn take_paid_page(&mut self, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<Vec<u8>>, semio_plugin::__job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand};
        let bytes = std::mem::size_of::<String>() + std::mem::size_of::<Option<Vec<u8>>>();
        if cx.should_yield() || cx.is_cancelled() || !self.page_ready() || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(None); }
        let page = std::mem::take(&mut self.svg).into_bytes();
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(page))
    }

    /// 📦️ Returns the completed SVG without copying it.
    pub(crate) fn finish(self) -> Option<Vec<u8>> {
        (self.phase == 2).then(|| self.svg.into_bytes())
    }
}

fn model_preview(snapshot: &EnergyModelSnapshot) -> Result<Vec<u8>, &'static str> {
    let mut preview = ModelPreview::default();
    while !preview.advance(snapshot, 256)? {}
    preview.finish().ok_or("preview serialization failed")
}

/// 📤️ The effects that hand the model to the user as a file of `format`; without a reader there is no note.
pub fn export_model(snapshot: &EnergyModelSnapshot, name: &str, format: &str, locale: Option<Locale>) -> Result<Vec<Effect>, Fault> {
    let model = snapshot.model.read();
    if matches!(format, "idf" | "epjson") && (!model.air_loops.is_empty() || !model.air_system_designs.is_empty()) {
        return Err(refusal(CENTRAL_AIR_EXPORT_CODE, CENTRAL_AIR_EXPORT_EN.replace("{format}", format), CENTRAL_AIR_EXPORT_DE.replace("{format}", format)).with_param("format", format));
    }
    let stem = file_stem(name);
    let written = |error: &dyn std::fmt::Display| refusal("energy.export.refused", format!("The model cannot be written as {format}: {error}"), format!("Das Modell kann nicht als {format} geschrieben werden: {error}")).with_param("format", format);
    let mut transfer_notice = None;
    let download = match format {
        "svg" => text_download(format!("{stem}.svg"), "image/svg+xml", model_preview(snapshot).map_err(|error| written(&error))?)?,
        "idf" => {
            let file = export::idf::serialize_noticed(snapshot).map_err(|error| written(&error))?;
            transfer_notice = energyplus_notice(snapshot, &file.notices, locale);
            text_download(format!("{stem}.idf"), "text/plain", file.value.into_bytes())?
        }
        "epjson" => {
            let file = export::epjson::serialize_bytes_noticed(snapshot).map_err(|error| written(&error))?;
            transfer_notice = energyplus_notice(snapshot, &file.notices, locale);
            text_download(format!("{stem}.epjson"), "application/json", file.value)?
        }
        "json" => text_download(format!("{stem}.json"), "application/json", export::json::serialize_bytes(snapshot).map_err(|error| written(&error))?)?,
        "txt" => text_download(format!("{stem}.energy"), "text/plain", export::txt::serialize_bytes(snapshot).map_err(|error| written(&error))?)?,
        "zip" => binary_download(format!("{stem}.zip"), "application/zip", &export::zip::serialize_bytes(snapshot).map_err(|error| written(&error))?),
        _ => return Err(refusal("energy.export.format", format!("Unknown model format '{format}'"), format!("Unbekanntes Modellformat „{format}“")).with_param("format", format)),
    };
    let told = locale.and_then(|locale| {
        if format == "svg" {
            let message = say(locale, "This SVG is a drawing of the elevation. Keep the Energy model file to continue editing.", "Diese SVG-Datei zeigt eine Ansicht. Behalten Sie die Energiemodell-Datei zur weiteren Bearbeitung.");
            return Some(Effect::Notify { message: message.into() });
        }
        if matches!(format, "json" | "txt" | "zip") && snapshot.selected_portable_weather().is_none()
            && snapshot.weather_link.get().as_ref().is_some_and(|link| crate::session::EnergyWeatherSource::of(link) == crate::session::EnergyWeatherSource::Linked) {
            let message = say(locale, "This export stores a link to the weather file. Select the file again when you open the model on another device.", "Dieser Export speichert eine Verknüpfung zur Wetterdatei. Wählen Sie die Datei erneut aus, wenn Sie das Modell auf einem anderen Gerät öffnen.");
            return Some(Effect::Notify { message: message.into() });
        }
        transfer_notice
    });
    Ok(std::iter::once(download).chain(told).collect())
}

/// 📤️ The effects that hand the per-surface results of the current run to the user as a file of `format`.
pub fn export_results<S: EnergyResultSource>(results: Option<&IndexedEnergyResults<S>>, surface_name: &dyn Fn(u32) -> String, name: &str, format: &str, locale: Option<Locale>) -> Result<Vec<Effect>, Fault> {
    let results = results.ok_or_else(|| refusal("energy.export.no-run", "There are no simulation results yet. Run the simulation first.", "Es gibt noch keine Simulationsergebnisse. Zuerst die Simulation ausführen."))?;
    let tables = || {
        [export::results_tables::surface_table(results.rows().map(|(id, [conduction_loss, conduction_gain, solar_transmitted, solar_absorbed])| {
            export::results_tables::SurfaceRow {
                id,
                name: surface_name(id),
                conduction_loss_kwh: f64::from(conduction_loss),
                conduction_gain_kwh: f64::from(conduction_gain),
                solar_transmitted_kwh: f64::from(solar_transmitted),
                solar_absorbed_kwh: f64::from(solar_absorbed),
            }
        }))]
    };
    let stem = file_stem(name);
    let written = |error: &dyn std::fmt::Display| refusal("energy.export.refused", format!("The results cannot be written as {format}: {error}"), format!("Die Ergebnisse können nicht als {format} geschrieben werden: {error}")).with_param("format", format);
    let download = match format {
        "csv" => text_download(format!("{stem}-surfaces.csv"), "text/csv", export::csv_results::serialize_tables(&tables()).map_err(|error| written(&error.message))?.bytes)?,
        "xlsx" => binary_download(format!("{stem}-surfaces.xlsx"), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", &export::xlsx_results::serialize_tables(&tables()).map_err(|error| written(&error.message))?.bytes),
        _ => return Err(refusal("energy.export.format", format!("Unknown result format '{format}'"), format!("Unbekanntes Ergebnisformat „{format}“")).with_param("format", format)),
    };
    let note = locale.map(|locale| Effect::Notify { message: say(locale, "The file holds the surface results of the current run only, not the zone, meter or time series tables", "Die Datei enthält nur die Flächenergebnisse des aktuellen Laufs, nicht die Zonen-, Zähler- oder Zeitreihentabellen").to_string() });
    Ok(std::iter::once(download).chain(note).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
