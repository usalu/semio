//! 📋️ forms <- csv — a definition or responses table (`tables::merge_grids` into an empty form); what the file cannot carry is reported as
//! warnings (`IoFidelity::Lossy`).
use crate::standards::v1::subsets::any::io::tables;
use semio_s_artifact_forms_forms_snapshot::FormsSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_forms_forms_snapshot::{forms_snapshot_with_state, FormQuestion, FormStep, FORMS_DOCUMENT_SCHEMA, FORM_BUILTIN_KINDS};
use semio_s_artifact_forms_forms_snapshot::FormQuestionOption;
use std::collections::HashSet;

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

/// ❌️ Why a question table is refused, at its spreadsheet row and column.
#[derive(Clone, Debug, PartialEq)]
pub struct CsvQuestionError {
    pub code: &'static str,
    pub line: u32,
    pub column: &'static str,
}

/// 📥️ One question of a question table with the step id its row names.
#[derive(Clone, Debug, PartialEq)]
pub struct CsvQuestion {
    pub step_id: String,
    pub question: FormQuestion,
}

fn csv_records(text: &str) -> Vec<Vec<String>> {
    semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with(text.trim_start_matches('\u{feff}'), false).records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect()
}

fn header(records: &[Vec<String>]) -> Vec<String> {
    records.first().map_or_else(Vec::new, |record| record.iter().map(|name| name.trim().to_lowercase()).collect())
}

/// 🔎️ Whether `text` lists questions by label instead of being a definition or responses table.
pub fn is_question_table(text: &str) -> bool {
    let records = csv_records(text);
    records.first().is_some_and(|columns| !tables::is_table_header(columns)) && header(&records).iter().any(|name| name == "label")
}

fn split_escaped(text: &str, separator: char) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut escaped = false;
    for character in text.chars() {
        if !escaped && character == separator {
            parts.push(String::new());
            continue;
        }
        escaped = !escaped && character == '\\';
        parts.last_mut().expect("one part").push(character);
    }
    parts
}

fn unescape(text: &str) -> String {
    let mut characters = text.trim().chars();
    let mut plain = String::new();
    while let Some(character) = characters.next() {
        plain.push(if character == '\\' { characters.next().unwrap_or(character) } else { character });
    }
    plain
}

fn option_list(cell: &str) -> Option<Vec<FormQuestionOption>> {
    let mut options: Vec<FormQuestionOption> = Vec::new();
    if cell.is_empty() { return Some(options); }
    for item in split_escaped(cell, '|') {
        let pieces = split_escaped(&item, '=');
        let value = unescape(&pieces[0]);
        let label = if pieces.len() > 1 { unescape(&pieces[1..].join("=")) } else { value.clone() };
        if value.is_empty() || options.iter().any(|option| option.value == value) { return None; }
        options.push(FormQuestionOption { value, label, src: None });
    }
    Some(options)
}

/// 📋️ The questions of a question table, the twin of the TypeScript `questionsFromCsv`.
pub fn questions_from_csv(text: &str) -> Result<Vec<CsvQuestion>, CsvQuestionError> {
    let records = csv_records(text);
    let columns = header(&records);
    if !columns.iter().any(|name| name == "label") { return Err(CsvQuestionError { code: "csvHeader", line: 1, column: "label" }); }
    let mut questions = Vec::new();
    let mut ids = HashSet::new();
    for (index, record) in records.iter().enumerate().skip(1) {
        if record.iter().all(|field| field.trim().is_empty()) { continue; }
        let line = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let cell = |name: &str| {
            let raw = columns.iter().position(|column| column == name).and_then(|at| record.get(at)).map_or("", String::as_str);
            raw.strip_prefix('\'').filter(|rest| rest.starts_with(['=', '+', '-', '@', '\t', '\r'])).unwrap_or(raw).trim()
        };
        let refuse = |code, column| CsvQuestionError { code, line, column };
        let label = cell("label");
        if label.is_empty() { return Err(refuse("csvLabel", "label")); }
        let named = Some(cell("kind")).filter(|kind| !kind.is_empty()).unwrap_or("text").to_lowercase();
        let kind = *FORM_BUILTIN_KINDS.iter().find(|known| known.to_lowercase() == named).ok_or_else(|| refuse("csvKind", "kind"))?;
        let flag = cell("required").to_lowercase();
        if !["", "true", "yes", "ja", "1", "x", "false", "no", "nein", "0"].contains(&flag.as_str()) { return Err(refuse("csvRequired", "required")); }
        let options = option_list(cell("options")).ok_or_else(|| refuse("csvOptions", "options"))?;
        let rows = option_list(cell("rows")).ok_or_else(|| refuse("csvRows", "rows"))?;
        if options.is_empty() && ["single", "multi", "ranking", "matrix"].contains(&kind) { return Err(refuse("csvOptions", "options")); }
        if rows.is_empty() && kind == "matrix" { return Err(refuse("csvRows", "rows")); }
        let id = Some(cell("id")).filter(|id| !id.is_empty()).map_or_else(|| format!("question-{line}"), str::to_string);
        if !ids.insert(id.clone()) { return Err(refuse("csvId", "id")); }
        let question = FormQuestion {
            label: label.to_string(),
            kind: kind.to_string(),
            required: (!flag.is_empty()).then(|| ["true", "yes", "ja", "1", "x"].contains(&flag.as_str())),
            options: (!options.is_empty()).then_some(options),
            rows: (!rows.is_empty()).then_some(rows),
            ..tables::blank_question(&id)
        };
        questions.push(CsvQuestion { step_id: cell("stepid").to_string(), question });
    }
    if questions.is_empty() { return Err(CsvQuestionError { code: "csvEmpty", line: 2, column: "label" }); }
    Ok(questions)
}

/// 🧱️ A question table as a form to append: one step per named step id, unnamed rows in `imported`.
pub fn question_table_snapshot(text: &str) -> Result<FormsSnapshot, CsvQuestionError> {
    let mut steps: Vec<FormStep> = Vec::new();
    for CsvQuestion { step_id, question } in questions_from_csv(text)? {
        let id = if step_id.is_empty() { "imported".to_string() } else { step_id };
        match steps.iter_mut().find(|step| step.id == id) {
            Some(step) => step.blocks.push(question),
            None => steps.push(FormStep { title: id.clone(), id, description: None, blocks: vec![question], condition: None }),
        }
    }
    Ok(forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), None, &steps))
}

pub struct CsvIntoForms;

impl Deserializer<FormsSnapshot> for CsvIntoForms {
    const FROM: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<FormsSnapshot> {
        let invalid = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
        let IoPayload::Binary(bytes) = payload else {
            return Err(invalid("CsvIntoForms: expected a binary csv payload".to_string()));
        };
        let table = <semio_s_artifact_stdio_csv::CsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(error.to_string()))?;
        let text = semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv_with(&table, "\r\n");
        if is_question_table(&text) {
            return question_table_snapshot(&text).map(semio_framework::io_schema::IoOutcome::clean).map_err(|error| invalid(format!("{} at row {}, column {}", error.code, error.line, error.column)));
        }
        let rows = table.records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect();
        tables::imported_snapshot(tables::merge_grids(&FormsSnapshot::default(), &[(String::new(), rows)]))
    }
}
