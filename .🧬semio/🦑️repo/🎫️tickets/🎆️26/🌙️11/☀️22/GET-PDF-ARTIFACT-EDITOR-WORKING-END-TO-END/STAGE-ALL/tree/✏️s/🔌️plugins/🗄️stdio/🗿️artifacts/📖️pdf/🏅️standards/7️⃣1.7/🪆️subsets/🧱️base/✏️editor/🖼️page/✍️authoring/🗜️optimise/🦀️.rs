//! 🗜️ "Optimise a copy": the first run measures the smaller copy and asks, naming both sizes and what a signed or protected document
//! loses or keeps; the confirmed run downloads it. A copy that is not smaller is never delivered.

use super::*;
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::ArtifactApp;
use semio_s_artifact_stdio_pdf_editor_document::paged_download;
use semio_s_artifact_stdio_pdf_io_export::standards::v1_7::subsets::base::io::export::{Optimisation, Optimised};

pub const OPTIMISE_TOOL: &str = "optimise-copy";

/// ☑️ What an optimise command asks for: the language of its notices and whether the person confirmed the dialog.
struct Request {
    german: bool,
    confirmed: bool,
}

fn request(payload: &str) -> Result<Request, Fault> {
    let value: serde_json::Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
    let text = |key: &str| value.get(key).and_then(serde_json::Value::as_str).unwrap_or("");
    Ok(Request { german: text("object") == "de", confirmed: text("text") == "confirmed" })
}

/// 📏️ A file size in the units and decimal mark of one language.
pub fn file_size(bytes: usize, german: bool) -> String {
    let (value, unit) = match bytes {
        0..1_000 => return format!("{bytes} B"),
        1_000..1_000_000 => (bytes as f64 / 1e3, "kB"),
        _ => (bytes as f64 / 1e6, "MB"),
    };
    let text = format!("{value:.1} {unit}");
    if german { text.replace('.', ",") } else { text }
}

/// 📋️ What the dialog says about one finished copy, in one language.
pub fn optimise_report(before: usize, after: usize, signed: bool, protected: bool, german: bool) -> String {
    let say = |en: &'static str, de: &'static str| if german { de } else { en };
    let saved = (before.saturating_sub(after) * 100) / before.max(1);
    let mut report = format!("{}: {}. {}: {} (-{saved} %).", say("Now", "Jetzt"), file_size(before, german), say("Optimised copy", "Optimierte Kopie"), file_size(after, german));
    report.push(' ');
    report.push_str(say("Nothing visible changes and your open document stays as it is.", "Sichtbar ändert sich nichts, und das geöffnete Dokument bleibt, wie es ist."));
    if signed {
        report.push(' ');
        report.push_str(say("Warning: this document is signed. Rewriting it invalidates the signatures, so the copy is downloaded without them.", "Warnung: Dieses Dokument ist signiert. Das Neuschreiben macht die Signaturen ungültig, deshalb wird die Kopie ohne sie heruntergeladen."));
    }
    if protected {
        report.push(' ');
        report.push_str(say("The copy keeps the password protection.", "Die Kopie behält den Kennwortschutz."));
    }
    report
}

fn not_smaller(before: usize, after: usize, german: bool) -> semio_plugin::Effect {
    let (before, after) = (file_size(before, german), file_size(after, german));
    let message = if german {
        format!("Die Datei ist bereits so klein wie möglich: jetzt {before}, neu geschrieben {after}. Es wurde nichts heruntergeladen.")
    } else {
        format!("The file is already as small as it gets: {before} now, {after} rewritten. Nothing was downloaded.")
    };
    semio_plugin::Effect::Notify { message }
}

fn refusal(error: impl std::fmt::Display, german: bool) -> semio_plugin::Effect {
    let lead = if german { "Es kann keine optimierte Kopie erstellt werden" } else { "No optimised copy can be made" };
    semio_plugin::Effect::Notify { message: format!("{lead}: {error}") }
}

fn question(optimised: &Optimised, snapshot: &PdfSnapshot, german: bool) -> semio_plugin::Effect {
    let text = |german| semio_framework_value::DslValue::String(optimise_report(optimised.before, optimised.bytes.len(), optimised.signed, snapshot.encryption.is_some(), german));
    let args = semio_framework_value::DslValue::object([
        ("confirmed".to_string(), semio_framework_value::DslValue::Bool(true)),
        ("object".to_string(), semio_framework_value::DslValue::String(if german { "de" } else { "en" }.to_string())),
        ("report_en".to_string(), text(false)),
        ("report_de".to_string(), text(true)),
    ]);
    semio_plugin::Effect::OpenDialog { req: semio_plugin::RequestId(3), dialog_id: OPTIMISE_TOOL.to_string(), args: Some(args) }
}

fn file_name(german: bool) -> &'static str {
    if german { "optimiert.pdf" } else { "optimised.pdf" }
}

/// 🖱️ The command in one go, for a host without retained jobs.
pub fn optimise_effects(snapshot: &PdfSnapshot, payload: &str) -> Result<Vec<semio_plugin::Effect>, Fault> {
    let Request { german, confirmed } = request(payload)?;
    let mut work = match Optimisation::new(snapshot) {
        Ok(work) => work,
        Err(error) => return Ok(vec![refusal(error, german)]),
    };
    let optimised = loop {
        if let Some(optimised) = work.step(snapshot).map_err(|error| fault(error.to_string()))? {
            break optimised;
        }
    };
    Ok(vec![match () {
        _ if !optimised.smaller() => not_smaller(optimised.before, optimised.bytes.len(), german),
        _ if !confirmed => question(&optimised, snapshot, german),
        _ => download_effect(file_name(german), &optimised.bytes)?,
    }])
}

/// 🧵️ The retained command: one paced step of the optimisation per turn, cancellable between turns.
pub struct OptimiseWork<A: ArtifactApp> {
    payload: fn(&A::Command) -> Option<&str>,
    maximum_items: usize,
    work: Option<Optimisation>,
}

impl<A: ArtifactApp> OptimiseWork<A> {
    pub fn new(payload: fn(&A::Command) -> Option<&str>, maximum_items: usize) -> Self {
        Self { payload, maximum_items, work: None }
    }
}

impl<A: ArtifactApp<Snapshot = PdfSnapshot>> ArtifactCommandWork<A> for OptimiseWork<A> {
    fn tool_id(&self) -> &'static str { OPTIMISE_TOOL }

    fn supports_checkpoint(&self) -> bool { false }

    fn extent(&self, command: &A::Command, _snapshot: &PdfSnapshot, _interaction: &semio_plugin::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        (self.payload)(command).map(|_| self.maximum_items)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(Fault::from("pdf-optimise-cancelled").into()); }
        let Some(payload) = (self.payload)(input.command) else { return Err(Fault::from("pdf-optimise-command-mismatch").into()) };
        if cx.fuel_remaining() < 1 { return Ok(ArtifactCommandWorkStep::Pending { stage: "optimise-yield", preview: b"" }); }
        cx.consume_fuel(1);
        let Request { german, confirmed } = request(payload)?;
        let snapshot = input.snapshot;
        let answer = |effect| -> ArtifactCommandWorkStep<A> { ArtifactCommandWorkStep::Complete(semio_plugin::Emit::effect(effect)) };
        let work = match &mut self.work {
            Some(work) => work,
            None => match Optimisation::new(snapshot) {
                Ok(work) => self.work.insert(work),
                Err(error) => return Ok(answer(refusal(error, german))),
            },
        };
        let Some(optimised) = work.step(snapshot).map_err(|error| fault(error.to_string()))? else {
            return Ok(ArtifactCommandWorkStep::Progress { stage: work.stage(), preview: b"" });
        };
        self.work = None;
        if !optimised.smaller() { return Ok(answer(not_smaller(optimised.before, optimised.bytes.len(), german))); }
        if !confirmed { return Ok(answer(question(&optimised, snapshot, german))); }
        let download = paged_download(OutputFile { name: file_name(german).to_string(), mime_type: "application/pdf", bytes: optimised.bytes })?;
        Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() })
    }
}

#[cfg(test)]
#[path = "../../🧪️tests/🔬️unit/🗜️optimise/🦀️.rs"]
mod tests;
