//! 🔁️ Procedure files in and out: the one mapping between a procedure scene (steps and variables) and the document exchange
//! model. A variable is an unordered list line `name = value`, a step a numbered line holding its kind, its parameters and
//! control bodies unordered lines below it. Values are JSON, so every format reads back exactly. The json file is the whole
//! procedure. What a format cannot hold comes back as a [`ProcedureNotice`].

use crate::{Dictionary, Path, ProcedureScene, ProcedureSnapshot, SemioFlowMutation, Step, Value};
use neural_engine::{Atom, ColdRetire};
pub use semio_s_artifact_stdio_exchange_document::Language;
use semio_s_artifact_stdio_exchange_document::{export_document, import_document, DocBlock, DocListItem, DocRun, DocumentFormat, Loss, SemioDocumentSnapshot};
use semio_s_artifact_stdio_semio_text_mutations::schema::mutations::{edit_run::EditRun, insert_run::InsertRun, remove_run::RemoveRun, SemioTextMutation};
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot;
use std::collections::BTreeMap;

/// 🏷️ The schema name a json procedure file carries.
pub const PROCEDURE_FILE_SCHEMA: &str = "procedure.document";
/// 🧱️ The most steps an imported file may hold.
pub const PROCEDURE_IMPORT_MAXIMUM_STEPS: usize = 2_000;
const MAXIMUM_DEPTH: usize = 64;
const TITLES: [&str; 6] = ["Procedure", "Prozedur", "Variables", "Variablen", "Steps", "Schritte"];

/// 🩺️ One thing a file could not hold, in both languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcedureNotice {
    pub code: String,
    pub english: String,
    pub german: String,
}

impl ProcedureNotice {
    fn new(code: &str, english: impl Into<String>, german: impl Into<String>) -> Self {
        Self { code: code.to_string(), english: english.into(), german: german.into() }
    }
}

fn notices_of(losses: &[Loss]) -> Vec<ProcedureNotice> {
    losses.iter().map(|loss| ProcedureNotice::new(loss.code(), loss.message(Language::En), loss.message(Language::De))).collect()
}

/// ⛔️ Why a file could not be written or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcedureExchangeError {
    pub english: String,
    pub german: String,
}

impl ProcedureExchangeError {
    fn new(english: impl Into<String>, german: impl Into<String>) -> Self {
        Self { english: english.into(), german: german.into() }
    }

    fn detail(error: impl std::fmt::Display) -> Self {
        let text = error.to_string();
        Self::new(text.clone(), text)
    }
}

impl std::fmt::Display for ProcedureExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.english)
    }
}

impl std::error::Error for ProcedureExchangeError {}

/// 📁️ The formats a procedure is written to and read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcedureFileFormat {
    Docx,
    Html,
    Json,
    Md,
    Pdf,
    Txt,
}

impl ProcedureFileFormat {
    pub const ALL: [Self; 6] = [Self::Docx, Self::Html, Self::Json, Self::Md, Self::Pdf, Self::Txt];
    /// 📥️ Every format but pdf, which keeps no list nesting.
    pub const IMPORTABLE: [Self; 5] = [Self::Docx, Self::Html, Self::Json, Self::Md, Self::Txt];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Html => "html",
            Self::Json => "json",
            Self::Md => "md",
            Self::Pdf => "pdf",
            Self::Txt => "txt",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Html => "text/html",
            Self::Json => "application/json",
            Self::Md => "text/markdown",
            Self::Pdf => "application/pdf",
            Self::Txt => "text/plain",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "docx" => Some(Self::Docx),
            "html" | "htm" => Some(Self::Html),
            "json" => Some(Self::Json),
            "md" | "markdown" => Some(Self::Md),
            "pdf" => Some(Self::Pdf),
            "txt" => Some(Self::Txt),
            _ => None,
        }
    }

    fn document_format(self) -> Option<DocumentFormat> {
        match self {
            Self::Docx => Some(DocumentFormat::Docx),
            Self::Html => Some(DocumentFormat::Html),
            Self::Md => Some(DocumentFormat::Md),
            Self::Pdf => Some(DocumentFormat::Pdf),
            Self::Txt => Some(DocumentFormat::Txt),
            Self::Json => None,
        }
    }
}

/// 🗂️ The whole procedure as one value: the body of the json file.
#[derive(Debug, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
struct ProcedureContent {
    schema: String,
    path: Path,
    #[value(default)]
    seed: BTreeMap<String, Value>,
}

/// 📤️ One written file.
#[derive(Clone, Debug, PartialEq)]
pub struct ProcedureExportedFile {
    pub name: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
    pub notices: Vec<ProcedureNotice>,
}

/// 📥️ One read file.
#[derive(Debug, PartialEq)]
pub struct ProcedureImportedFile {
    pub scene: ProcedureScene,
    pub notices: Vec<ProcedureNotice>,
}

fn json_value(value: &Value) -> String {
    let mut out = String::new();
    let (mut inside, mut escaped, mut space) = (false, false, false);
    for character in semio_framework_pack_json::to_json_string(value).chars() {
        if inside && character == ' ' && space {
            out.push_str("\\u0020");
            space = false;
            continue;
        }
        space = inside && character == ' ';
        if escaped {
            escaped = false;
        } else if inside && character == '\\' {
            escaped = true;
        } else if character == '"' {
            inside = !inside;
        }
        out.push(character);
    }
    out
}

fn name_needs_quotes(name: &str) -> bool {
    name.is_empty() || name.starts_with('"') || name.trim() != name || name.contains("  ") || name.chars().any(|character| character.is_control() || character == '=' || character == ':')
}

fn write_name(name: &str) -> String {
    if name_needs_quotes(name) {
        json_value(&Value::Atom(Atom::String(name.to_string())))
    } else {
        name.to_string()
    }
}

fn parse_value(text: &str) -> Option<Value> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

fn quoted_prefix(text: &str) -> Option<(String, &str)> {
    let mut escaped = false;
    let end = text.char_indices().skip(1).find(|(_, character)| {
        let closes = !escaped && *character == '"';
        escaped = !escaped && *character == '\\';
        closes
    })?;
    let (quoted, rest) = text.split_at(end.0 + 1);
    match parse_value(quoted)? {
        Value::Atom(Atom::String(name)) => Some((name, rest)),
        other => {
            other.retire_cold();
            None
        }
    }
}

/// 🔑️ `name = value`; a value that is no JSON is the plain text itself.
fn read_assignment(text: &str) -> Option<(String, Value)> {
    let (name, rest) = if text.starts_with('"') {
        quoted_prefix(text)?
    } else {
        let at = text.find('=')?;
        (text[..at].trim().to_string(), &text[at..])
    };
    let value = rest.trim_start().strip_prefix('=')?.trim();
    Some((name, parse_value(value).unwrap_or_else(|| Value::Atom(Atom::String(value.to_string())))))
}

fn read_slot(text: &str) -> Option<String> {
    if text.starts_with('"') {
        let (name, rest) = quoted_prefix(text)?;
        return (rest.trim() == ":").then_some(name);
    }
    let name = text.strip_suffix(':')?.trim();
    (!name.is_empty()).then(|| name.to_string())
}

fn read_kind(text: &str) -> Option<String> {
    if text.starts_with('"') {
        let (name, rest) = quoted_prefix(text)?;
        return rest.trim().is_empty().then_some(name);
    }
    (!text.is_empty() && !text.contains(char::is_whitespace)).then(|| text.to_string())
}

fn assignment(name: &str, value: &Value) -> String {
    format!("{} = {}", write_name(name), json_value(value))
}

fn paragraph(text: String) -> DocBlock {
    DocBlock::Paragraph { style_id: None, runs: vec![DocRun::plain(text)] }
}

fn item(text: String) -> DocListItem {
    DocListItem { blocks: vec![paragraph(text)] }
}

fn step_list(steps: &[Step]) -> DocBlock {
    let items = steps
        .iter()
        .map(|step| {
            let mut entry = item(write_name(&step.kind));
            let mut details: Vec<DocListItem> = step.params.iter().map(|(name, value)| item(assignment(name, value))).collect();
            details.extend(step.bodies.iter().filter(|(_, body)| !body.steps.is_empty()).map(|(slot, body)| {
                let mut slot_item = item(format!("{}:", write_name(slot)));
                slot_item.blocks.push(step_list(&body.steps));
                slot_item
            }));
            if !details.is_empty() {
                entry.blocks.push(DocBlock::List { ordered: false, items: details });
            }
            entry
        })
        .collect();
    DocBlock::List { ordered: true, items }
}

/// 📜️ The plain-text form: the same lines as the lists, with their markers and two spaces per level.
fn text_lines(block: &DocBlock, depth: usize, out: &mut Vec<DocBlock>) {
    match block {
        DocBlock::List { ordered, items } => {
            for (index, entry) in items.iter().enumerate() {
                for inner in &entry.blocks {
                    match inner {
                        DocBlock::Paragraph { runs, .. } => {
                            let marker = if *ordered { format!("{}.", index + 1) } else { "-".to_string() };
                            let text: String = runs.iter().map(|run| run.text.as_str()).collect();
                            out.push(paragraph(format!("{}{marker} {text}", "  ".repeat(depth))));
                        }
                        nested => text_lines(nested, depth + 1, out),
                    }
                }
            }
        }
        other => out.push(other.clone()),
    }
}

/// 🧾️ The exchange document of a scene; `headings` adds localized titles, which a reader ignores.
pub fn procedure_document(scene: &ProcedureScene, headings: Option<Language>) -> SemioDocumentSnapshot {
    let heading = |level: u8, english: &str, german: &str| headings.map(|language| DocBlock::Heading { level, style_id: None, runs: vec![DocRun::plain(if language == Language::De { german } else { english })] });
    let mut blocks: Vec<DocBlock> = heading(1, "Procedure", "Prozedur").into_iter().collect();
    if !scene.seed.is_empty() {
        blocks.extend(heading(2, "Variables", "Variablen"));
        blocks.push(DocBlock::List { ordered: false, items: scene.seed.iter().map(|(name, value)| item(assignment(name, value))).collect() });
    }
    if !scene.path.steps.is_empty() {
        blocks.extend(heading(2, "Steps", "Schritte"));
        blocks.push(step_list(&scene.path.steps));
    }
    SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() }
}

struct Line {
    depth: usize,
    ordered: Option<bool>,
    text: String,
}

fn marked(line: &str) -> (Option<bool>, &str) {
    if let Some(rest) = ["- ", "* ", "• "].iter().find_map(|marker| line.strip_prefix(marker)) {
        return (Some(false), rest);
    }
    let digits = line.len() - line.trim_start_matches(|character: char| character.is_ascii_digit()).len();
    match line[digits..].strip_prefix(". ").or_else(|| line[digits..].strip_prefix(") ")) {
        Some(rest) if digits > 0 => (Some(true), rest),
        _ => (None, line),
    }
}

fn plain_lines(text: &str, out: &mut Vec<Line>) {
    for line in text.split('\n') {
        let indent: usize = line.chars().take_while(|character| character.is_whitespace()).map(|character| if character == '\t' { 2 } else { 1 }).sum();
        let (ordered, rest) = marked(line.trim_start());
        if !rest.trim().is_empty() {
            out.push(Line { depth: indent / 2, ordered, text: rest.trim().to_string() });
        }
    }
}

fn collect_lines(blocks: &[DocBlock], out: &mut Vec<Line>, ignored: &mut usize) {
    for block in blocks {
        match block {
            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => plain_lines(&runs.iter().map(|run| run.text.as_str()).collect::<String>(), out),
            DocBlock::Code { text, .. } => plain_lines(text, out),
            DocBlock::Quote { blocks } => collect_lines(blocks, out, ignored),
            DocBlock::List { .. } => list_lines(block, 0, out, ignored),
            DocBlock::PageBreak => {}
            DocBlock::Table { .. } | DocBlock::Image { .. } => *ignored += 1,
        }
    }
}

fn list_lines(block: &DocBlock, depth: usize, out: &mut Vec<Line>, ignored: &mut usize) {
    let DocBlock::List { ordered, items } = block else { return };
    for entry in items {
        for (index, inner) in entry.blocks.iter().enumerate() {
            match inner {
                DocBlock::Paragraph { runs, .. } => {
                    let text = runs.iter().map(|run| run.text.as_str()).collect::<String>().trim().to_string();
                    if !text.is_empty() {
                        out.push(Line { depth, ordered: (index == 0).then_some(*ordered), text });
                    }
                }
                DocBlock::List { .. } => list_lines(inner, depth + 1, out, ignored),
                _ => *ignored += 1,
            }
        }
    }
}

struct Reader {
    lines: Vec<Line>,
    at: usize,
    steps: usize,
    ignored: usize,
}

impl Reader {
    fn steps(&mut self, minimum: usize, level: usize, out: &mut Vec<Step>) -> Result<(), ProcedureExchangeError> {
        while let Some(line) = self.lines.get(self.at).filter(|line| line.depth >= minimum && line.ordered == Some(true)) {
            let depth = line.depth;
            let kind = read_kind(&line.text);
            self.at += 1;
            let Some(kind) = kind else {
                self.ignored += 1;
                continue;
            };
            self.steps += 1;
            if self.steps > PROCEDURE_IMPORT_MAXIMUM_STEPS {
                return Err(ProcedureExchangeError::new(format!("the file holds more than {PROCEDURE_IMPORT_MAXIMUM_STEPS} steps"), format!("die Datei enthält mehr als {PROCEDURE_IMPORT_MAXIMUM_STEPS} Schritte")));
            }
            let mut step = Step { id: format!("step-{}", self.steps), kind, params: Dictionary::new(), bodies: BTreeMap::new() };
            self.details(depth, level, &mut step)?;
            out.push(step);
        }
        Ok(())
    }

    fn details(&mut self, depth: usize, level: usize, step: &mut Step) -> Result<(), ProcedureExchangeError> {
        while let Some(line) = self.lines.get(self.at).filter(|line| line.depth > depth) {
            let (child, unordered) = (line.depth, line.ordered == Some(false));
            if let Some((name, value)) = unordered.then(|| read_assignment(&line.text)).flatten() {
                self.at += 1;
                step.params = std::mem::take(&mut step.params).insert(name, value);
                continue;
            }
            let slot = unordered.then(|| read_slot(&line.text)).flatten();
            self.at += 1;
            match slot {
                Some(slot) if level < MAXIMUM_DEPTH => {
                    let mut body = Path::new();
                    self.steps(child + 1, level + 1, &mut body.steps)?;
                    if !body.steps.is_empty() {
                        step.bodies.insert(slot, body);
                    }
                }
                _ => self.ignored += 1,
            }
        }
        Ok(())
    }
}

/// 📖️ The scene an exchange document describes; lines that are neither a step, a parameter, a slot nor a variable are
/// counted in one notice, and a document with such lines only is refused.
pub fn scene_from_document(document: &SemioDocumentSnapshot) -> Result<ProcedureImportedFile, ProcedureExchangeError> {
    let mut reader = Reader { lines: Vec::new(), at: 0, steps: 0, ignored: 0 };
    collect_lines(&document.blocks, &mut reader.lines, &mut reader.ignored);
    let mut scene = ProcedureScene::default();
    while let Some(line) = reader.lines.get(reader.at) {
        if line.ordered == Some(true) {
            reader.steps(0, 0, &mut scene.path.steps)?;
            continue;
        }
        let unordered = line.ordered == Some(false);
        if let Some((name, value)) = unordered.then(|| read_assignment(&line.text)).flatten() {
            if let Some(replaced) = scene.seed.insert(name, value) {
                replaced.retire_cold();
            }
        } else if unordered || !TITLES.contains(&line.text.as_str()) {
            reader.ignored += 1;
        }
        reader.at += 1;
    }
    if reader.ignored > 0 && scene.path.steps.is_empty() && scene.seed.is_empty() {
        return Err(ProcedureExchangeError::new("the file holds no procedure steps or variables", "die Datei enthält keine Prozedurschritte oder Variablen"));
    }
    let ignored = reader.ignored;
    let notices = (ignored > 0).then(|| ProcedureNotice::new("procedure.content-ignored", format!("{ignored} parts of the file are no step, parameter or variable and were not imported."), format!("{ignored} Teile der Datei sind weder Schritt noch Parameter noch Variable und wurden nicht übernommen."))).into_iter().collect();
    Ok(ProcedureImportedFile { scene, notices })
}

fn numbered_in_order(steps: &[Step], next: &mut usize) -> bool {
    steps.iter().all(|step| {
        *next += 1;
        step.id == format!("step-{next}") && step.bodies.values().all(|body| numbered_in_order(&body.steps, next))
    })
}

/// 📤️ Writes a scene as a file of `format`; `headings` names the language of the titles, if one is known.
pub fn export_scene(scene: &ProcedureScene, format: ProcedureFileFormat, headings: Option<Language>) -> Result<ProcedureExportedFile, ProcedureExchangeError> {
    let mut notices = Vec::new();
    let bytes = match format.document_format() {
        None => {
            let content = ProcedureContent { schema: PROCEDURE_FILE_SCHEMA.into(), path: scene.path.clone(), seed: scene.seed.clone() };
            let text = semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&content)));
            content.seed.into_values().for_each(ColdRetire::retire_cold);
            text.into_bytes()
        }
        Some(target) => {
            if !numbered_in_order(&scene.path.steps, &mut 0) {
                notices.push(ProcedureNotice::new("procedure.step-ids-dropped", "Step identifiers are not kept in this format; an import numbers the steps anew.", "Schrittkennungen werden in diesem Format nicht gespeichert; beim Import werden die Schritte neu nummeriert."));
            }
            let mut document = procedure_document(scene, headings);
            if target == DocumentFormat::Txt {
                let mut blocks = Vec::new();
                document.blocks.iter().for_each(|block| text_lines(block, 0, &mut blocks));
                document.blocks = blocks;
            }
            let exported = export_document(&document, target).map_err(ProcedureExchangeError::detail)?;
            notices.extend(notices_of(&exported.losses).into_iter().filter(|notice| !(target == DocumentFormat::Txt && notice.code == "exchange.formatting-dropped")));
            exported.bytes
        }
    };
    Ok(ProcedureExportedFile { name: format!("procedure.{}", format.extension()), media_type: format.media_type(), bytes, notices })
}

/// 📥️ Reads a file of `format`.
pub fn import_scene(bytes: &[u8], format: ProcedureFileFormat) -> Result<ProcedureImportedFile, ProcedureExchangeError> {
    let unsupported = || ProcedureExchangeError::new("pdf keeps no list nesting and is not imported", "PDF behält keine Listenschachtelung und wird nicht importiert");
    match format.document_format() {
        None => {
            let text = std::str::from_utf8(bytes).map_err(ProcedureExchangeError::detail)?;
            let mut content: ProcedureContent = semio_framework_pack_json::from_json_str(text.strip_prefix('\u{feff}').unwrap_or(text), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(ProcedureExchangeError::detail)?;
            let scene = ProcedureScene { path: std::mem::take(&mut content.path), seed: std::mem::take(&mut content.seed) };
            if content.schema != PROCEDURE_FILE_SCHEMA {
                return Err(ProcedureExchangeError::new(format!("the json is not a {PROCEDURE_FILE_SCHEMA} file"), format!("die JSON-Datei ist keine {PROCEDURE_FILE_SCHEMA}-Datei")));
            }
            Ok(ProcedureImportedFile { scene, notices: Vec::new() })
        }
        Some(DocumentFormat::Pdf) => Err(unsupported()),
        Some(source) => {
            let read = import_document(bytes, source).map_err(ProcedureExchangeError::detail)?;
            let mut imported = scene_from_document(&read.document)?;
            imported.notices.splice(0..0, notices_of(&read.losses));
            Ok(imported)
        }
    }
}

/// 📥️ Reads a file by its name's extension.
pub fn import_named_file(name: &str, bytes: &[u8]) -> Result<ProcedureImportedFile, ProcedureExchangeError> {
    let format = name.rsplit_once('.').and_then(|(_, extension)| ProcedureFileFormat::from_extension(extension)).ok_or_else(|| ProcedureExchangeError::new(format!("\"{name}\" is not a docx, html, json, md or txt file"), format!("„{name}“ ist keine docx-, html-, json-, md- oder txt-Datei")))?;
    import_scene(bytes, format)
}

/// 🌱️ The text child leaves that turn `base` into the variables of `next`.
pub fn seed_leaves(base: &SemioTextSnapshot, next: &BTreeMap<String, Value>) -> Vec<SemioTextMutation> {
    if crate::seed_from_text_content_snapshot(base) == *next {
        return Vec::new();
    }
    let target = crate::text_content_snapshot_from_seed(next).runs;
    let mut leaves: Vec<SemioTextMutation> = (target.len()..base.runs.len()).rev().map(|index| SemioTextMutation::RemoveRun(RemoveRun { index })).collect();
    for (index, run) in target.into_iter().enumerate() {
        leaves.push(if index < base.runs.len() { SemioTextMutation::EditRun(EditRun { index, new_text: run.content }) } else { SemioTextMutation::InsertRun(InsertRun { index, run }) });
    }
    leaves
}

/// 🧬️ One edit that turns the program and variables of the composed children into the imported scene.
pub fn procedure_import_emit<C, D>(snapshot: &ProcedureSnapshot, base: &ProcedureScene, base_text: &SemioTextSnapshot, next: &ProcedureScene) -> semio_plugin::Emit<crate::ProcedureMutation, C, D> {
    let flow: Vec<SemioFlowMutation> = crate::procedure_flow_leaves(&base.path, &next.path);
    let mut emit: semio_plugin::Emit<crate::ProcedureMutation, C, D> = crate::procedure_child_emit(snapshot, flow);
    let text = seed_leaves(base_text, &next.seed);
    if !text.is_empty() {
        emit.child_preparations.push_back(semio_plugin::app::ChildEmitPreparation::of::<SemioTextSnapshot, _>("text", &snapshot.text.child_id, text));
    }
    emit
}

/// 🧩️ A leaf's export of a parent document, whose content is known only when its children are derivable.
pub fn export_snapshot(snapshot: &ProcedureSnapshot, format: ProcedureFileFormat) -> Result<ProcedureExportedFile, ProcedureExchangeError> {
    let scene = crate::procedure_derivable_scene(snapshot).ok_or_else(|| ProcedureExchangeError::new("the steps live in the composed flow and text members, which this conversion does not receive; export from the editor", "die Schritte liegen in den zusammengesetzten Flow- und Text-Teilen, die diese Umwandlung nicht erhält; exportiere im Editor"))?;
    export_scene(&scene, format, None)
}

/// 🧩️ A leaf's import: only a program a parent document can name by itself (empty or the bundled demo); anything else is
/// refused rather than dropped.
pub fn import_snapshot(bytes: &[u8], format: ProcedureFileFormat) -> Result<(ProcedureSnapshot, Vec<ProcedureNotice>), ProcedureExchangeError> {
    let imported = import_scene(bytes, format)?;
    let demo = crate::examples::demo::snapshot();
    let snapshot = [ProcedureSnapshot::default(), demo].into_iter().find(|snapshot| crate::procedure_derivable_scene(snapshot).as_ref() == Some(&imported.scene));
    let snapshot = snapshot.ok_or_else(|| ProcedureExchangeError::new("this conversion cannot create the composed flow and text members; import the file in the editor", "diese Umwandlung kann die zusammengesetzten Flow- und Text-Teile nicht anlegen; importiere die Datei im Editor"))?;
    Ok((snapshot, imported.notices))
}

/// ⛔️ A leaf's refusal.
pub fn text_error(leaf: &str, error: ProcedureExchangeError) -> semio_framework_diagnostic::TextError {
    semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{leaf}: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1))
}

/// 🩺️ The notices as io diagnostics.
pub fn diagnostics(notices: &[ProcedureNotice]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    use semio_framework_diagnostic::{Diagnostic, FaultCode, Severity, TextSpan};
    notices.iter().map(|notice| Diagnostic { code: FaultCode::new(notice.code.clone()), severity: Severity::Warning, span: TextSpan::at(1, 1), message: notice.english.clone(), expected: None, scope: Default::default() }).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
