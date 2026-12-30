//! 🫥️ Applying redactions and removing hidden information: the confirmation that names what goes, and the stepped, cancellable work that cleans the document and replaces it with a freshly written one.

use super::*;
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{ActionRef, ArtifactApp, DialogDefinition, NoConfigMutation, NoDraftMutation};
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::STDIO_PDF17_DOCUMENT_SCHEMA;
use std::marker::PhantomData;

pub const REMOVAL_TOOLS: [&str; 2] = ["apply-redactions", "remove-hidden-information"];
const CONFIRMED: &str = "confirmed";
const UNITS: u64 = 8;

/// 🔐️ The dialog that asks for the passwords and permissions; its fields are those of `set-encryption`.
pub fn protection_dialog() -> DialogDefinition {
    DialogDefinition::new(PROTECTION_DIALOG, LocalizedLabel::native("Protect document", "Dokument schützen"), ActionRef::new(PROTECTION_DIALOG))
        .body(LocalizedLabel::native("A password to open the file, a password to change its permissions, or both. The passwords are kept only on this device and are not part of the history or the shared document.", "Ein Kennwort zum Öffnen der Datei, eines zum Ändern der Berechtigungen oder beide. Die Kennwörter bleiben nur auf diesem Gerät und sind weder Teil des Verlaufs noch des geteilten Dokuments."))
        .args(super::windows::protection_args())
        .submit_label(LocalizedLabel::native("Protect", "Schützen"))
}

/// 🗜️ The dialog that names the sizes of an optimised copy before it is downloaded; its body is the report the measuring run seeds.
pub fn optimise_dialog() -> DialogDefinition {
    DialogDefinition::new("optimise-copy", LocalizedLabel::native("Optimise a copy", "Optimierte Kopie erstellen"), ActionRef::new("optimise-copy"))
        .body(LocalizedLabel::native("{report_en}", "{report_de}"))
        .submit_label(LocalizedLabel::native("Download copy", "Kopie herunterladen"))
}

/// ☑️ The payload text of a removal the person confirmed in its dialog, empty before that.
pub fn removal_confirmation(args: Option<&semio_framework_value::DslValue>) -> String {
    let entries = args.and_then(semio_framework_value::DslValue::as_object).unwrap_or_default();
    let confirmed = entries.iter().any(|(key, value)| key == CONFIRMED && matches!(value, semio_framework_value::DslValue::Bool(true)));
    if confirmed { CONFIRMED.to_string() } else { String::new() }
}

fn is_confirmed(payload: &str) -> bool {
    serde_json::from_str::<Value>(payload).is_ok_and(|value| value.get("text").and_then(Value::as_str) == Some(CONFIRMED))
}

/// 🗨️ The two confirmations; the body is the report seeded by [`removal_report`], and dismissing one dispatches nothing.
pub fn removal_dialogs() -> Vec<DialogDefinition> {
    [
        (REMOVAL_TOOLS[0], LocalizedLabel::native("Apply redactions?", "Schwärzungen anwenden?"), LocalizedLabel::native("Apply redactions", "Schwärzungen anwenden")),
        (REMOVAL_TOOLS[1], LocalizedLabel::native("Remove hidden information?", "Verborgene Informationen entfernen?"), LocalizedLabel::native("Remove", "Entfernen")),
    ]
    .into_iter()
    .map(|(id, title, submit)| DialogDefinition::new(id, title, ActionRef::new(id)).body(LocalizedLabel::native("{report_en}", "{report_de}")).submit_label(submit))
    .collect()
}

/// 📋️ What a removal of this document takes out, what it costs in declared conformance and what it cannot reach, in one language.
pub fn removal_report(snapshot: &PdfSnapshot, redacting: bool, locale: Locale) -> String {
    let say = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    let mut listed: Vec<String> = Vec::new();
    if redacting {
        let marks = snapshot.pages.iter().flat_map(|page| &page.annotations).filter(|annotation| matches!(annotation.kind, PdfAnnotationKind::Redact { .. })).count();
        listed.push(format!("{} ({marks})", say("Everything under the redaction marks", "Alles unter den Schwärzungsmarkierungen")));
    }
    listed.extend(hidden_information(snapshot).into_iter().map(|entry| format!("{} ({})", say(entry.en, entry.de), entry.count)));
    listed.push(say("earlier versions and unused objects of the file", "frühere Fassungen und ungenutzte Objekte der Datei").to_string());
    let mut report = format!("{} {}. {}", say("Will be removed:", "Entfernt wird:"), listed.join(", "), say("This cannot be undone.", "Dies lässt sich nicht rückgängig machen."));
    let retained = redacting.then(|| retained_claim(snapshot)).flatten();
    let lost: Vec<String> = declared_claims(snapshot).into_iter().filter(|claim| retained.as_ref() != Some(claim)).map(|claim| claim.name).collect();
    if !lost.is_empty() {
        report.push_str(&format!(" {} {}.", say("Warning: the file will no longer conform to", "Warnung: Die Datei entspricht danach nicht mehr"), lost.join(", ")));
    }
    if let Some(claim) = retained {
        report.push_str(&format!(" {} {}; {}", say("The file keeps declaring", "Die Datei erklärt weiterhin"), claim.name, say("check it with a validator.", "prüfen Sie dies mit einem Validator.")));
    }
    report.push(' ');
    report.push_str(say(
        "Only this open document and what you save or export from now on is cleaned. The original file, copies, a synced folder until your next edit, and the history keep the removed content. A shared document is never redacted: others keep seeing the content. Where the app refuses the change, it gives you the cleaned PDF instead, as a new document on your device or as a download. Save the PDF and share that file, not the shared document.",
        "Bereinigt werden nur dieses geöffnete Dokument und was Sie ab jetzt speichern oder exportieren. Die Originaldatei, Kopien, ein synchronisierter Ordner bis zu Ihrer nächsten Änderung und der Verlauf behalten die entfernten Inhalte. Ein geteiltes Dokument wird nie geschwärzt: Andere sehen die Inhalte weiterhin. Wo die App die Änderung ablehnt, gibt sie Ihnen stattdessen das bereinigte PDF, als neues Dokument auf Ihrem Gerät oder als Download. Speichern Sie das PDF und geben Sie diese Datei weiter, nicht das geteilte Dokument.",
    ));
    report.push(' ');
    report.push_str(say(
        "Embedded fonts may still reveal which characters were removed. Text repeated or recognised invisibly outside the marked areas stays.",
        "Eingebettete Schriften können weiterhin verraten, welche Zeichen entfernt wurden. Wiederholter oder unsichtbar erkannter Text außerhalb der markierten Bereiche bleibt.",
    ));
    report
}

/// 🗨️ Asks before a removal; refuses right away what would be refused after confirming for the document as a whole.
fn confirmation(snapshot: &PdfSnapshot, tool: &str) -> Result<semio_plugin::Emit<PdfMutation>, Fault> {
    let redacting = tool == REMOVAL_TOOLS[0];
    Removal::new(snapshot, redacting)?;
    let text = |locale| semio_framework_value::DslValue::String(removal_report(snapshot, redacting, locale));
    let args = semio_framework_value::DslValue::object([(CONFIRMED.to_string(), semio_framework_value::DslValue::Bool(true)), ("report_en".to_string(), text(Locale::En)), ("report_de".to_string(), text(Locale::De))]);
    Ok(semio_plugin::Emit::effect(semio_plugin::Effect::OpenDialog { req: semio_plugin::RequestId(1), dialog_id: tool.to_string(), args: Some(args) }))
}

enum Stage {
    Inspect,
    Clean(Removal),
    Rewrite(PdfSnapshot),
    Done,
}

/// 🚶️ One removal advanced a checkpoint at a time: inspect, one page per step, then the rewrite. Nothing leaves it before the last step, so cancelling changes nothing.
pub struct RemovalRun {
    redacting: bool,
    stage: Stage,
}

impl RemovalRun {
    pub fn new(tool: &str) -> Self {
        Self { redacting: tool == REMOVAL_TOOLS[0], stage: Stage::Inspect }
    }

    /// 👣️ Advances to the next checkpoint; answers the whole-document replacement once the last one is passed. A cancelled or failed run is over.
    pub fn advance(&mut self, snapshot: &PdfSnapshot, cancelled: bool) -> Result<Option<semio_plugin::Emit<PdfMutation>>, Fault> {
        let stage = std::mem::replace(&mut self.stage, Stage::Done);
        if cancelled {
            return Err(Fault::from("pdf-removal-cancelled"));
        }
        self.stage = match stage {
            Stage::Inspect => Stage::Clean(Removal::new(snapshot, self.redacting)?),
            Stage::Clean(mut removal) => {
                if removal.step()? { Stage::Clean(removal) } else { Stage::Rewrite(removal.finish()) }
            }
            Stage::Rewrite(cleaned) => {
                let effect = semio_s_artifact_stdio_contract::load_example_effect(&rewritten_whole(&cleaned)?, STDIO_PDF17_DOCUMENT_SCHEMA);
                return Ok(Some(semio_plugin::Emit::effect(effect)));
            }
            Stage::Done => return Err(Fault::from("pdf-removal-finished")),
        };
        Ok(None)
    }
}

/// 🚀️ The removal verbs for hosts that do not step them: unconfirmed it asks, confirmed it runs to completion.
pub fn emit_removal(snapshot: &PdfSnapshot, tool: &str, payload: &str) -> Result<semio_plugin::Emit<PdfMutation>, Fault> {
    if !is_confirmed(payload) {
        return confirmation(snapshot, tool);
    }
    let mut run = RemovalRun::new(tool);
    loop {
        if let Some(emit) = run.advance(snapshot, false)? {
            return Ok(emit);
        }
    }
}

/// 🧵️ Retained work of a removal: a checkpoint per scheduler step, with progress, fuel yielding and cancellation between steps.
pub struct RemovalWork<A: ArtifactApp> {
    tool: &'static str,
    payload: fn(&A::Command) -> Option<&str>,
    maximum_items: usize,
    run: RemovalRun,
    app: PhantomData<fn() -> A>,
}

impl<A: ArtifactApp> RemovalWork<A> {
    pub fn new(tool: &'static str, payload: fn(&A::Command) -> Option<&str>, maximum_items: usize) -> Self {
        Self { tool, payload, maximum_items, run: RemovalRun::new(tool), app: PhantomData }
    }
}

impl<A: ArtifactApp<Snapshot = PdfSnapshot, Mutation = PdfMutation, ConfigMutation = NoConfigMutation, DraftMutation = NoDraftMutation>> ArtifactCommandWork<A> for RemovalWork<A> {
    fn tool_id(&self) -> &'static str {
        self.tool
    }

    fn extent(&self, command: &A::Command, _snapshot: &PdfSnapshot, _interaction: &semio_plugin::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        (self.payload)(command).map(|_| self.maximum_items)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        let Some(payload) = (self.payload)(input.command) else { return Err(Fault::from("pdf-removal-command-mismatch").into()) };
        if !cx.is_cancelled() && cx.fuel_remaining() < UNITS {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "removal-yield", preview: b"" });
        }
        cx.consume_fuel(UNITS);
        if !cx.is_cancelled() && !is_confirmed(payload) {
            return confirmation(input.snapshot, self.tool).map(ArtifactCommandWorkStep::Complete).map_err(OriginalTurnFailure::from);
        }
        match self.run.advance(input.snapshot, cx.is_cancelled()).map_err(OriginalTurnFailure::from)? {
            Some(emit) => Ok(ArtifactCommandWorkStep::Complete(emit)),
            None => Ok(ArtifactCommandWorkStep::Progress { stage: "removal", preview: b"" }),
        }
    }
}
