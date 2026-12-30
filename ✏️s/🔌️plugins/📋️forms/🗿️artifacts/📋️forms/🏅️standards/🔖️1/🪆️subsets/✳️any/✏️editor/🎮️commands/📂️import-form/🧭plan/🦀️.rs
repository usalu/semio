//! 🧭️ What importing a file means: read it through the io registry, say where it is wrong, preview the change and turn it
//! into the events of one undo step. A backup replaces the design and adds the submissions the form does not hold; a
//! question table appends its questions.

use crate::mutations::change_form_setting::mutation::{ChangeFormSetting, FormSetting};
use crate::forms_config::{ImportProblem, ImportSummary};
use crate::op::FormMutation;
use crate::schema::definition::{FormsDefinition, FormsSettings};
use crate::schema::response::FormsResponse;
use crate::{FormStep, FormsSnapshot};
use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::import::deserializers::artifacts::csv::v_rfc4180::any::{is_question_table, question_table_snapshot};
use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::import_file;
use semio_framework::io_schema::{IoPayload, CARRIER_TEXT};
use semio_framework_value::{DslValue, FromValue, NativeDecodeControl, NativeEncodeControl, ToValue};
use semio_os_kernel::io::io_mechanism::IoRunControl;

pub const IMPORT_FILE_MAXIMUM_BYTES: usize = 8 * 1024 * 1024;
pub const IMPORT_PAYLOAD_MAXIMUM_BYTES: usize = IMPORT_FILE_MAXIMUM_BYTES.div_ceil(3) * 4 + 128;
/// 🧳️ The read content a preview may hold between the pick and the decision.
pub const IMPORT_PENDING_MAXIMUM_BYTES: usize = 160 * 1024;
pub use crate::forms_config::ImportPreview;
pub const IMPORT_ACCEPT: &str = ".forms,.json,.zip,.csv";
const NAMED_CHANGES: usize = 5;

/// 📦️ The content of a read file.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ImportedForm {
    pub append: bool,
    pub title: Option<String>,
    pub definition: FormsDefinition,
    pub responses: Vec<FormsResponse>,
}

fn line_column(text: &str, offset: usize) -> (u32, u32) {
    let mut end = offset.min(text.len());
    while !text.is_char_boundary(end) { end -= 1; }
    let before = &text[..end];
    (before.matches('\n').count() as u32 + 1, before.rsplit('\n').next().unwrap_or_default().chars().count() as u32 + 1)
}

fn utf8(bytes: &[u8]) -> Result<&str, ImportProblem> {
    std::str::from_utf8(bytes).map(|text| text.trim_start_matches('\u{feff}')).map_err(|error| {
        let (line, column) = line_column(std::str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or_default(), error.valid_up_to());
        ImportProblem::at("encoding", line, column)
    })
}

/// 🛤️ Runs the registry row reading `artifact_kind` into a form.
fn route(artifact_kind: &str, payload: IoPayload) -> Option<FormsSnapshot> {
    let entry = semio_s_artifact_forms_forms_archive_codecs::import_entries().iter().find(|entry| entry.from.artifact_kind == artifact_kind)?;
    let bytes = 1usize << 26;
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: bytes / 64, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 128 };
    let mut decoding = |_| true;
    let mut encoding = |_| true;
    let mut decode = NativeDecodeControl::new(bytes, &mut decoding);
    let mut encode = NativeEncodeControl::new(bytes, &mut encoding);
    let outcome = (entry.run)(&payload, &mut IoRunControl::new(&mut decode, &mut encode, grant)).ok()?;
    let IoPayload::Binary(native) = outcome.value else { return None };
    <FormsSnapshot as pack::snapshot::ArtifactNativeSnapshot>::decode_native_snapshot(pack::snapshot::NativeSnapshotInput::Binary(&native), &mut decode).ok()
}

fn json_offset(error: &semio_framework_pack_json::JsonError, end: usize) -> usize {
    use semio_framework_pack_json::JsonError;
    match error {
        JsonError::UnexpectedByte { offset, .. } | JsonError::ControlCharacterInString { offset, .. } | JsonError::DuplicateMember { offset, .. } => *offset,
        JsonError::InvalidNumber(offset) | JsonError::InvalidEscape(offset) | JsonError::InvalidUnicodeEscape(offset) | JsonError::UnpairedSurrogate(offset) | JsonError::TrailingData(offset) => *offset,
        _ => end,
    }
}

/// 📍️ Names the first place of a JSON document that is not a form.
fn json_problem(text: &str) -> ImportProblem {
    let document = match semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject) {
        Ok(document) => semio_framework_pack_json::to_dsl_value(&document),
        Err(error) => {
            let offset = json_offset(&error, text.len());
            let (line, column) = line_column(text, offset);
            return ImportProblem::at("syntax", line, column);
        }
    };
    let member = |value: &DslValue, name: &str| value.as_object().and_then(|entries| entries.iter().find(|(key, _)| key == name)).map(|(_, value)| value.clone());
    let list = |value: Option<DslValue>| match value { Some(DslValue::Array(items)) => Some(items), _ => None };
    if member(&document, "schema").as_ref().and_then(DslValue::as_str) != Some("forms.form") { return ImportProblem::path("envelope", "schema"); }
    let Some(definition) = member(&document, "definition") else { return ImportProblem::path("envelope", "definition") };
    let Some(steps) = list(member(&definition, "steps")) else { return ImportProblem::path("field", "definition.steps") };
    for (page, step) in steps.into_iter().enumerate() {
        for (position, block) in list(member(&step, "blocks")).unwrap_or_default().into_iter().enumerate() {
            if <crate::FormQuestion as FromValue>::from_value(block).is_err() { return ImportProblem::path("field", format!("definition.steps[{page}].blocks[{position}]")); }
        }
        if <FormStep as FromValue>::from_value(step).is_err() { return ImportProblem::path("field", format!("definition.steps[{page}]")); }
    }
    match <FormsDefinition as FromValue>::from_value(definition) {
        Ok(definition) if definition.validate().is_ok() => {}
        _ => return ImportProblem::path("field", "definition"),
    }
    let mut ids = std::collections::HashSet::new();
    for (position, response) in list(member(&document, "responses")).unwrap_or_default().into_iter().enumerate() {
        match <FormsResponse as FromValue>::from_value(response) {
            Ok(response) if response.validate().is_ok() && ids.insert(response.id.clone()) => {}
            _ => return ImportProblem::path("field", format!("responses[{position}]")),
        }
    }
    ImportProblem::path("field", "$")
}

fn extension(name: &str) -> String {
    name.rsplit_once('.').map_or_else(String::new, |(_, extension)| extension.to_ascii_lowercase())
}

/// 🔎️ Finds the elements of the top-level `responses` array, a slice of the text at a time.
#[derive(Default)]
struct ResponseScan {
    position: usize,
    depth: usize,
    quoted: Option<usize>,
    escaped: bool,
    named: bool,
    keyed: bool,
    open: Option<usize>,
    close: Option<usize>,
    element: usize,
    spans: Vec<(usize, usize)>,
}

impl ResponseScan {
    fn advance(&mut self, text: &str, budget: usize) -> bool {
        let bytes = text.as_bytes();
        let end = self.position.saturating_add(budget).min(bytes.len());
        while self.position < end {
            let (position, byte) = (self.position, bytes[self.position]);
            self.position += 1;
            if let Some(start) = self.quoted {
                if self.escaped {
                    self.escaped = false;
                } else if byte == b'\\' {
                    self.escaped = true;
                } else if byte == b'"' {
                    self.quoted = None;
                    if self.depth == 1 { self.named = &bytes[start + 1..position] == b"responses"; }
                }
                continue;
            }
            let inside = self.open.is_some() && self.close.is_none();
            match byte {
                b'"' => self.quoted = Some(position),
                b':' if self.depth == 1 => self.keyed = self.named,
                b'{' | b'[' => {
                    if byte == b'[' && self.depth == 1 && self.keyed && self.open.is_none() {
                        self.open = Some(position);
                        self.element = position + 1;
                    }
                    self.depth += 1;
                }
                b'}' | b']' => {
                    self.depth = self.depth.saturating_sub(1);
                    if inside && self.depth == 1 {
                        if !self.spans.is_empty() || !text[self.element..position].trim().is_empty() { self.spans.push((self.element, position)); }
                        self.close = Some(position);
                    }
                }
                b',' if self.depth == 1 => self.keyed = false,
                b',' if self.depth == 2 && inside => {
                    self.spans.push((self.element, position));
                    self.element = position + 1;
                }
                _ => {}
            }
        }
        self.position >= bytes.len()
    }

    /// ✂️ The document with the array emptied, its line breaks kept so places keep their line.
    fn design(&self, text: &str) -> String {
        match (self.open, self.close) {
            (Some(open), Some(close)) => format!("{}{}{}", &text[..=open], "\n".repeat(text[open + 1..close].matches('\n').count()), &text[close..]),
            _ => text.to_string(),
        }
    }
}

const SCAN_SLICE: usize = 256 * 1024;

enum ReadStage {
    Start(Vec<u8>),
    Scan { text: String, scan: ResponseScan },
    Responses { form: ImportedForm, text: String, spans: Vec<(usize, usize)>, next: usize, ids: std::collections::HashSet<String> },
    Finished,
}

/// 📶️ What one advance of a reader did.
pub enum Reading {
    Working(&'static str),
    Done(Result<ImportedForm, ImportProblem>),
}

/// 🧵️ Reads one picked file in turns: the format and design first, then one response per turn.
pub struct ImportReader {
    name: String,
    stage: ReadStage,
}

fn imported(name: &str, format: &str, snapshot: FormsSnapshot) -> Result<ImportedForm, ImportProblem> {
    snapshot.validate().map_err(|_| ImportProblem::path("field", "definition"))?;
    let append = format == "csv";
    let mut definition = snapshot.definition;
    if append {
        let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
        for step in definition.steps.iter_mut().filter(|step| step.id == "imported") { step.title = stem.to_string(); }
    }
    Ok(ImportedForm { append, title: snapshot.title, definition, responses: snapshot.responses })
}

impl ImportReader {
    pub fn new(name: &str, bytes: Vec<u8>) -> Self {
        Self { name: name.to_string(), stage: ReadStage::Start(bytes) }
    }

    fn start(&mut self, bytes: Vec<u8>) -> Result<Reading, ImportProblem> {
        if bytes.len() > IMPORT_FILE_MAXIMUM_BYTES { return Err(ImportProblem::new("size")); }
        let format = match extension(&self.name).as_str() {
            known @ ("json" | "zip" | "forms" | "csv") => known.to_string(),
            _ if bytes.starts_with(b"PK") => "zip".to_string(),
            _ if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) == Some(&b'{') => "json".to_string(),
            _ => return Err(ImportProblem::new("format")),
        };
        let snapshot = match format.as_str() {
            "zip" => {
                let archive = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::decode_zip(&bytes).map_err(|_| ImportProblem::new("archive"))?;
                if let Some(entry) = archive.entries.iter().find(|entry| entry.name == "snapshot.json") {
                    self.stage = ReadStage::Scan { text: utf8(&entry.data)?.to_string(), scan: ResponseScan::default() };
                    return Ok(Reading::Working("reading"));
                }
                route("s.stdio.zip", IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&archive))).ok_or_else(|| ImportProblem::new("archive"))?
            }
            "csv" => {
                let text = utf8(&bytes)?;
                if is_question_table(text) {
                    let snapshot = question_table_snapshot(text).map_err(|error| ImportProblem { code: error.code.into(), line: error.line, column: 0, path: error.column.into() })?;
                    return Ok(Reading::Done(imported(&self.name, &format, snapshot)));
                }
                let merged = import_file(&FormsSnapshot::default(), "questions.csv", text.as_bytes()).map_err(|_| ImportProblem::new("field"))?;
                if merged.steps.iter().all(|step| step.blocks.is_empty()) && merged.responses.is_empty() { return Err(ImportProblem::at("field", 1, 1)); }
                let table = semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with(text, false);
                route("s.stdio.csv", IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&table))).ok_or_else(|| ImportProblem::new("field"))?
            }
            "forms" => {
                let text = utf8(&bytes)?;
                match route(CARRIER_TEXT.artifact_kind, IoPayload::Text(text.to_string())) {
                    Some(snapshot) => snapshot,
                    None => return Err(<FormsSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).err().map_or_else(|| ImportProblem::new("field"), |error| ImportProblem::at("syntax", error.span.line, error.span.column))),
                }
            }
            _ => {
                self.stage = ReadStage::Scan { text: utf8(&bytes)?.to_string(), scan: ResponseScan::default() };
                return Ok(Reading::Working("reading"));
            }
        };
        Ok(Reading::Done(imported(&self.name, &format, snapshot)))
    }

    fn turn(&mut self) -> Result<Reading, ImportProblem> {
        match std::mem::replace(&mut self.stage, ReadStage::Finished) {
            ReadStage::Start(bytes) => self.start(bytes),
            ReadStage::Scan { text, mut scan } => {
                if !scan.advance(&text, SCAN_SLICE) {
                    self.stage = ReadStage::Scan { text, scan };
                    return Ok(Reading::Working("reading"));
                }
                let design = scan.design(&text);
                let Some(snapshot) = route("s.stdio.json", IoPayload::Binary(design.into_bytes())) else { return Err(json_problem(&text)) };
                let form = imported(&self.name, "json", snapshot)?;
                let spans = std::mem::take(&mut scan.spans);
                self.stage = ReadStage::Responses { form, text, spans, next: 0, ids: Default::default() };
                Ok(Reading::Working("responses"))
            }
            ReadStage::Responses { mut form, text, spans, next, mut ids } => {
                let Some(&(start, end)) = spans.get(next) else { return Ok(Reading::Done(Ok(form))) };
                let source = &text[start..end];
                if let Err(error) = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject) {
                    let (line, column) = line_column(&text, start + json_offset(&error, source.len()));
                    return Err(ImportProblem::at("syntax", line, column));
                }
                match semio_framework_pack_json::from_json_str::<FormsResponse>(source, semio_framework_pack_json::JsonMemberPolicy::Reject) {
                    Ok(response) if response.validate().is_ok() && ids.insert(response.id.clone()) => form.responses.push(response),
                    _ => return Err(ImportProblem::path("field", format!("responses[{next}]"))),
                }
                self.stage = ReadStage::Responses { form, text, spans, next: next + 1, ids };
                Ok(Reading::Working("responses"))
            }
            ReadStage::Finished => Err(ImportProblem::new("field")),
        }
    }

    pub fn advance(&mut self) -> Reading {
        self.turn().unwrap_or_else(|problem| Reading::Done(Err(problem)))
    }
}

/// 📖️ Reads one picked file into a form at once, by its extension and, without a known one, by its first bytes.
pub fn read_import(name: &str, bytes: &[u8]) -> Result<ImportedForm, ImportProblem> {
    let mut reader = ImportReader::new(name, bytes.to_vec());
    loop {
        if let Reading::Done(result) = reader.advance() { return result; }
    }
}

fn unique(wanted: &str, taken: &mut std::collections::HashSet<String>) -> String {
    let mut candidate = wanted.to_string();
    let mut suffix = 1;
    while !taken.insert(candidate.clone()) {
        suffix += 1;
        candidate = format!("{wanted}-{suffix}");
    }
    candidate
}

/// 📐️ The design and title the form holds after the import.
fn design_after(current: &FormsSnapshot, incoming: &ImportedForm) -> (Option<String>, FormsDefinition) {
    if !incoming.append { return (incoming.title.clone(), incoming.definition.clone()); }
    let mut definition = current.definition.clone();
    let mut steps: std::collections::HashSet<String> = definition.steps.iter().map(|step| step.id.clone()).collect();
    let mut questions: std::collections::HashSet<String> = definition.steps.iter().flat_map(|step| &step.blocks).map(|question| question.id.clone()).collect();
    for step in &incoming.definition.steps {
        let mut step = step.clone();
        step.id = unique(&step.id, &mut steps);
        for question in &mut step.blocks { question.id = unique(&question.id, &mut questions); }
        definition.steps.push(step);
    }
    (current.title.clone(), definition)
}

fn settings(definition: &FormsDefinition) -> [FormSetting; 15] {
    let settings = definition.settings.clone().unwrap_or_else(FormsSettings::default);
    [
        FormSetting::Description(definition.description.clone()),
        FormSetting::Welcome(definition.welcome.clone()),
        FormSetting::Thanks(definition.thanks.clone()),
        FormSetting::Theme(definition.theme.clone()),
        FormSetting::SubmitLabel(settings.submit_label),
        FormSetting::ShowProgress(settings.show_progress),
        FormSetting::Review(settings.review),
        FormSetting::Closed(settings.closed),
        FormSetting::ResponseLimit(settings.response_limit),
        FormSetting::ShowAnswers(settings.show_answers),
        FormSetting::OpensAt(settings.opens_at),
        FormSetting::ClosesAt(settings.closes_at),
        FormSetting::ShuffleQuestions(settings.shuffle_questions),
        FormSetting::ShuffleOptions(settings.shuffle_options),
        FormSetting::Results(definition.results.clone()),
    ]
}

/// 📝️ The events that turn the authored design of `current` into `title` and `definition`; saved answers stay.
pub fn design_operations(current: &FormsSnapshot, title: &Option<String>, definition: &FormsDefinition) -> Vec<FormMutation> {
    use crate::mutations::{change_form_title, create_step, delete_step};
    let mut operations = Vec::new();
    if *title != current.title {
        operations.push(FormMutation::ChangeFormTitle(change_form_title::mutation::ChangeFormTitle { new_title: title.clone(), expected: None }));
    }
    if current.definition.steps != definition.steps {
        let kept = current.definition.steps.iter().zip(&definition.steps).take_while(|(before, after)| before == after).count();
        operations.extend(current.definition.steps[kept..].iter().map(|step| FormMutation::DeleteStep(delete_step::mutation::DeleteStep { id: step.id.clone() })));
        operations.extend(definition.steps[kept..].iter().map(|step| FormMutation::CreateStep(create_step::mutation::CreateStep { step: step.clone(), index: None })));
    }
    let mut changed: Vec<FormSetting> = settings(&current.definition).into_iter().zip(settings(definition)).filter(|(before, after)| before != after).map(|(_, change)| change).collect();
    let instant = |settings: Option<&FormsSettings>, value: fn(&FormsSettings) -> Option<&String>| settings.and_then(value).and_then(|value| crate::schema::definition::schedule_instant(value));
    if instant(definition.settings.as_ref(), |settings| settings.opens_at.as_ref()).zip(instant(current.definition.settings.as_ref(), |settings| settings.closes_at.as_ref())).is_some_and(|(opens, closes)| opens >= closes) {
        changed.sort_by_key(|change| matches!(change, FormSetting::OpensAt(_)));
    }
    operations.extend(changed.into_iter().map(|change| FormMutation::ChangeFormSetting(ChangeFormSetting { change, expected: None })));
    operations
}

/// 📤️ Every event of the import, published by one command and therefore undone by one undo.
pub fn import_operations(current: &FormsSnapshot, incoming: &ImportedForm) -> Vec<FormMutation> {
    let mut plan = ImportPlan::new(current, incoming.clone(), true);
    while plan.advance() {}
    plan.operations
}

pub fn import_summary(current: &FormsSnapshot, incoming: &ImportedForm) -> ImportSummary {
    let mut plan = ImportPlan::new(current, incoming.clone(), false);
    while plan.advance() {}
    plan.summary
}

/// 🧵️ Compares the design at once and then takes one submission per turn.
pub struct ImportPlan {
    pub summary: ImportSummary,
    pub operations: Vec<FormMutation>,
    pub incoming: ImportedForm,
    held: std::collections::HashSet<String>,
    next: usize,
    applying: bool,
}

impl ImportPlan {
    pub fn new(current: &FormsSnapshot, incoming: ImportedForm, applying: bool) -> Self {
        let (title, definition) = design_after(current, &incoming);
        let operations = if applying { design_operations(current, &title, &definition) } else { Vec::new() };
        let held = current.responses.iter().map(|response| response.id.clone()).collect();
        Self { summary: design_summary(current, &title, &definition), operations, incoming, held, next: 0, applying }
    }

    /// 👣️ Takes one submission; answers whether there was one.
    pub fn advance(&mut self) -> bool {
        use crate::mutations::commit_response::mutation::CommitResponse;
        let Some(response) = self.incoming.responses.get(self.next) else { return false };
        self.next += 1;
        if self.held.contains(&response.id) {
            self.summary.responses_present += 1;
        } else {
            self.summary.responses_added += 1;
            if self.applying { self.operations.push(FormMutation::CommitResponse(CommitResponse { response: response.clone(), index: None, restore: Some(true) })); }
        }
        true
    }
}

fn design_summary(current: &FormsSnapshot, title: &Option<String>, definition: &FormsDefinition) -> ImportSummary {
    let questions = |definition: &FormsDefinition| definition.steps.iter().flat_map(|step| step.blocks.iter().map(move |question| (step.id.clone(), question.clone()))).collect::<Vec<_>>();
    let (before, after) = (questions(&current.definition), questions(definition));
    let by_id: std::collections::HashMap<&str, &(String, crate::FormQuestion)> = before.iter().map(|entry| (entry.1.id.as_str(), entry)).collect();
    let after_ids: std::collections::HashSet<&str> = after.iter().map(|entry| entry.1.id.as_str()).collect();
    let pages = |definition: &FormsDefinition| definition.steps.iter().map(|step| step.id.clone()).collect::<std::collections::HashSet<_>>();
    let (pages_before, pages_after) = (pages(&current.definition), pages(definition));
    let added: Vec<String> = after.iter().filter(|entry| !by_id.contains_key(entry.1.id.as_str())).map(|entry| entry.1.label.clone()).collect();
    let removed: Vec<String> = before.iter().filter(|entry| !after_ids.contains(entry.1.id.as_str())).map(|entry| entry.1.label.clone()).collect();
    ImportSummary {
        title: *title != current.title,
        settings: settings(&current.definition) != settings(definition),
        pages_added: pages_after.difference(&pages_before).count() as u32,
        pages_removed: pages_before.difference(&pages_after).count() as u32,
        questions_added: added.len() as u32,
        questions_removed: removed.len() as u32,
        questions_changed: after.iter().filter(|entry| by_id.get(entry.1.id.as_str()).is_some_and(|known| *known != *entry)).count() as u32,
        added: added.into_iter().take(NAMED_CHANGES).collect(),
        removed: removed.into_iter().take(NAMED_CHANGES).collect(),
        ..Default::default()
    }
}

pub const DIGEST_SEED: u64 = 0xcbf2_9ce4_8422_2325;

/// 🔏️ Folds more bytes into the identity of a previewed file, so a second pick applies exactly what was previewed.
pub fn digest(seed: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(seed, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

pub fn encode<T: ToValue>(value: &T) -> String {
    semio_framework_pack_json::to_json_string(value)
}

pub fn decode<T: FromValue>(text: &str) -> Option<T> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}
