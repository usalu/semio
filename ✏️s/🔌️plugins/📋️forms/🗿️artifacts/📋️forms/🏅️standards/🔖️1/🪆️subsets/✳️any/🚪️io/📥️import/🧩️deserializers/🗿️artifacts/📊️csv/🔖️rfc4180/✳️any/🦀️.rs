//! 📥️ forms <- csv — the question grid (`question_grid`) read back: `label` is required, `kind`, `required`, `options`,
//! `rows`, `id` and `stepId` are optional and found by their header name. Every refusal names its spreadsheet row and column.
//!
//! 🔖 `IoFidelity::Lossy`: only questions travel; the caller appends them to a form.

use semio_s_artifact_forms_forms_snapshot::{forms_snapshot_with_state, FormQuestion, FormStep, FormsSnapshot, FORMS_DOCUMENT_SCHEMA, FORM_BUILTIN_KINDS};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_framework_value::{DslValue, FromValue};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_csv::CsvSnapshot;

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

/// ❌️ Why a question table was refused; `line` is the spreadsheet row, the header being row 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvQuestionError {
    pub code: &'static str,
    pub line: u32,
    pub column: &'static str,
}

/// ✂️ Splits on `separator` outside `\\` escapes, keeping the escapes for the next split.
fn split_escaped(text: &str, separator: char) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut escaped = false;
    for character in text.chars() {
        if !escaped && character == separator {
            parts.push(String::new());
            continue;
        }
        escaped = !escaped && character == '\\';
        parts.last_mut().expect("at least one part").push(character);
    }
    parts
}

fn unescape(text: &str) -> String {
    let mut result = String::new();
    let mut escaped = false;
    for character in text.trim().chars() {
        if !escaped && character == '\\' {
            escaped = true;
            continue;
        }
        escaped = false;
        result.push(character);
    }
    result
}

fn option_list(cell: &str) -> Option<Vec<(String, String)>> {
    if cell.is_empty() { return Some(Vec::new()); }
    let mut options: Vec<(String, String)> = Vec::new();
    for item in split_escaped(cell, '|') {
        let pieces = split_escaped(&item, '=');
        let value = unescape(&pieces[0]);
        let label = if pieces.len() > 1 { unescape(&pieces[1..].join("=")) } else { value.clone() };
        if value.is_empty() || options.iter().any(|(existing, _)| *existing == value) { return None; }
        options.push((value, label));
    }
    Some(options)
}

/// 🛡️ Removes the apostrophe the export put in front of a formula-like cell.
fn unguarded(cell: &str) -> &str {
    cell.strip_prefix('\'').filter(|rest| rest.starts_with(['=', '+', '-', '@', '\t', '\r'])).unwrap_or(cell)
}

/// 📋️ The questions of a question table, each with the step id its row names.
pub fn questions_from_csv(table: &CsvSnapshot) -> Result<Vec<(String, FormQuestion)>, CsvQuestionError> {
    let refuse = |code, line: usize, column| CsvQuestionError { code, line: line as u32, column };
    let header: Vec<String> = table.records.first().map(|record| record.fields.iter().map(|field| field.value.trim_start_matches('\u{feff}').trim().to_ascii_lowercase()).collect()).unwrap_or_default();
    let position = |name: &str| header.iter().position(|column| column == name);
    let (id, step, label, kind, required, options, rows) = (position("id"), position("stepid"), position("label"), position("kind"), position("required"), position("options"), position("rows"));
    let Some(label) = label else { return Err(refuse("csvHeader", 1, "label")) };
    let mut questions = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for (index, record) in table.records.iter().enumerate().skip(1) {
        let line = index + 1;
        if record.fields.iter().all(|field| field.value.trim().is_empty()) { continue; }
        let cell = |column: Option<usize>| column.and_then(|column| record.fields.get(column)).map_or("", |field| unguarded(&field.value).trim());
        if cell(Some(label)).is_empty() { return Err(refuse("csvLabel", line, "label")); }
        let kind = Some(cell(kind)).filter(|kind| !kind.is_empty()).unwrap_or("text");
        let Some(kind) = FORM_BUILTIN_KINDS.iter().find(|known| known.eq_ignore_ascii_case(kind)) else { return Err(refuse("csvKind", line, "kind")) };
        let required = match cell(required).to_ascii_lowercase().as_str() {
            "" => None,
            "true" | "yes" | "ja" | "1" | "x" => Some(true),
            "false" | "no" | "nein" | "0" => Some(false),
            _ => return Err(refuse("csvRequired", line, "required")),
        };
        let Some(options) = option_list(cell(options)) else { return Err(refuse("csvOptions", line, "options")) };
        let Some(rows) = option_list(cell(rows)) else { return Err(refuse("csvRows", line, "rows")) };
        if options.is_empty() && matches!(*kind, "single" | "multi" | "ranking" | "matrix") { return Err(refuse("csvOptions", line, "options")); }
        if rows.is_empty() && *kind == "matrix" { return Err(refuse("csvRows", line, "rows")); }
        let identity = Some(cell(id)).filter(|id| !id.is_empty()).map_or_else(|| format!("question-{line}"), str::to_owned);
        if !ids.insert(identity.clone()) { return Err(refuse("csvId", line, "id")); }
        let text = |value: &str| DslValue::String(value.to_string());
        let entries = |list: Vec<(String, String)>| DslValue::Array(list.into_iter().map(|(value, label)| DslValue::Object(vec![("value".into(), DslValue::String(value)), ("label".into(), DslValue::String(label))])).collect());
        let mut block = vec![("id".to_string(), text(&identity)), ("label".to_string(), text(cell(Some(label)))), ("kind".to_string(), text(kind))];
        if let Some(required) = required { block.push(("required".into(), DslValue::Bool(required))); }
        if !options.is_empty() { block.push(("options".into(), entries(options))); }
        if !rows.is_empty() { block.push(("rows".into(), entries(rows))); }
        let question = <FormQuestion as FromValue>::from_value(DslValue::Object(block)).map_err(|_| refuse("csvRow", line, "label"))?;
        questions.push((cell(step).to_string(), question));
    }
    if questions.is_empty() { return Err(refuse("csvEmpty", 2, "label")); }
    Ok(questions)
}

pub struct CsvIntoForms;

impl Deserializer<FormsSnapshot> for CsvIntoForms {
    const FROM: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<FormsSnapshot> {
        let invalid = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
        let IoPayload::Binary(bytes) = payload else { return Err(invalid("CsvIntoForms: expected a binary csv snapshot".to_string())) };
        let table = <CsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|_| invalid("CsvIntoForms: the csv snapshot does not decode".to_string()))?;
        let mut steps: Vec<FormStep> = Vec::new();
        for (step, question) in questions_from_csv(&table).map_err(|error| invalid(format!("CsvIntoForms: {} at row {}, column {}", error.code, error.line, error.column)))? {
            let id = if step.is_empty() { "imported".to_string() } else { step };
            match steps.iter_mut().find(|existing| existing.id == id) {
                Some(existing) => existing.blocks.push(question),
                None => steps.push(FormStep { id: id.clone(), title: id, description: None, blocks: vec![question], condition: None }),
            }
        }
        Ok(IoOutcome::clean(forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), None, &steps)))
    }
}
