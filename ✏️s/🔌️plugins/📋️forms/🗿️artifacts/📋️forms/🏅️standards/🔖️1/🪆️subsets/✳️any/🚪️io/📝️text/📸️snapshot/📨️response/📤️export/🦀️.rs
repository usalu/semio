//! 📤️ Response interchange: JSON keeps typed submissions, CSV and XLSX carry one readable column per question.

use crate::schema::definition::FormsDefinition;
use crate::schema::response::report::scoring::score;
use crate::schema::response::report::{answer_text, column_index, definition_columns, extend_columns, iso_timestamp, ReportColumn, ReportWords};
use crate::schema::response::{FormsAnswer, FormsResponse};
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_csv::{CsvField, CsvRecord, CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
use std::collections::{HashMap, HashSet};

pub const TABLE_COLUMNS: [&str; 2] = ["responseId", "submittedAt"];
pub const RESPONSE_COLUMNS: [&str; 7] = ["responseId", "submittedAt", "definitionVersion", "questionId", "label", "kind", "valueJson"];
/// 💯️ Added after [`TABLE_COLUMNS`] when the form scores a question.
pub const SCORE_COLUMNS: [&str; 2] = ["score", "maximumScore"];
const EXPORT_WORDS: ReportWords<'static> = ReportWords { yes: "true", no: "false", signature: "signature", day_first: false };

/// 🛡️ A leading `=`, `+`, `-`, `@`, tab or carriage return would run as a spreadsheet formula, so such text is prefixed with an apostrophe.
pub fn safe_cell(text: String) -> String {
    if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{text}") } else { text }
}

fn cell(column: &ReportColumn, value: &DslValue) -> String {
    match value {
        DslValue::String(text) if matches!(column.kind.as_str(), "date" | "dateTime" | "time") => safe_cell(text.clone()),
        DslValue::Number(_) => answer_text(column, value, &EXPORT_WORDS),
        value => safe_cell(answer_text(column, value, &EXPORT_WORDS)),
    }
}

/// 🧾️ The byte order mark that makes Excel read a CSV file as UTF-8.
pub const BYTE_ORDER_MARK: char = '\u{feff}';

#[derive(Clone, Debug, PartialEq)]
enum TablePart {
    Whole,
    Row(String),
    Field(usize),
}

#[derive(Clone, Debug)]
struct TableColumn {
    column: usize,
    part: TablePart,
    label: String,
}

/// 🗂️ The wide response table: one column per question, one per matrix row and one per vector part. It grows as responses are scanned.
#[derive(Clone, Debug)]
pub struct ResponseTable {
    columns: Vec<ReportColumn>,
    index: HashMap<String, usize>,
    parts: Vec<Vec<TableColumn>>,
    row_keys: Vec<HashSet<String>>,
    scoring: Option<FormsDefinition>,
}

impl ResponseTable {
    pub fn new(definition: &FormsDefinition) -> Self {
        let columns = definition_columns(definition);
        let index = column_index(&columns);
        let parts: Vec<Vec<TableColumn>> = columns.iter().enumerate().map(|(position, column)| {
            let question = definition.steps.iter().flat_map(|step| &step.blocks).find(|question| question.id == column.id);
            let fields: Vec<String> = question.and_then(|question| question.fields.as_ref()).into_iter().flatten().map(|field| field.label.clone().unwrap_or_else(|| field.key.clone())).collect();
            match column.kind.as_str() {
                "matrix" if !column.rows.is_empty() => column.rows.iter().map(|(value, label)| TableColumn { column: position, part: TablePart::Row(value.clone()), label: label.clone() }).collect(),
                "vector" if !fields.is_empty() => fields.into_iter().enumerate().map(|(field, label)| TableColumn { column: position, part: TablePart::Field(field), label }).collect(),
                _ => vec![TableColumn { column: position, part: TablePart::Whole, label: String::new() }],
            }
        }).collect();
        let scoring = definition.steps.iter().flat_map(|step| &step.blocks).any(|question| question.score.is_some()).then(|| definition.clone());
        let row_keys = parts.iter().map(|items| items.iter().filter_map(|part| match &part.part { TablePart::Row(row) => Some(row.clone()), _ => None }).collect()).collect();
        Self { columns, index, parts, row_keys, scoring }
    }

    /// ➕️ Adds the columns one response needs beyond the current definition: retired questions, matrix rows and vector parts.
    pub fn scan(&mut self, response: &FormsResponse) {
        let known = self.columns.len();
        extend_columns(&mut self.columns, &mut self.index, response);
        for position in known..self.columns.len() {
            self.parts.push(vec![TableColumn { column: position, part: TablePart::Whole, label: String::new() }]);
            self.row_keys.push(HashSet::new());
        }
        for answer in &response.answers {
            let Some(&position) = self.index.get(&answer.question_id) else { continue };
            let parts = &mut self.parts[position];
            match &answer.value {
                DslValue::Object(entries) if parts.iter().all(|part| matches!(part.part, TablePart::Row(_))) => {
                    for (row, _) in entries {
                        if !self.row_keys[position].contains(row.as_str()) {
                            self.row_keys[position].insert(row.clone());
                            parts.push(TableColumn { column: position, part: TablePart::Row(row.clone()), label: row.clone() });
                        }
                    }
                }
                DslValue::Array(items) if parts.iter().all(|part| matches!(part.part, TablePart::Field(_))) => {
                    for field in parts.len()..items.len() {
                        parts.push(TableColumn { column: position, part: TablePart::Field(field), label: (field + 1).to_string() });
                    }
                }
                _ => {}
            }
        }
    }

    /// 🏷️ Question labels as headers; a repeated label is told apart by its question id, a part follows in brackets.
    pub fn header(&self) -> Vec<String> {
        let fixed: Vec<&str> = TABLE_COLUMNS.into_iter().chain(SCORE_COLUMNS.into_iter().filter(|_| self.scoring.is_some())).collect();
        let mut uses: HashMap<&str, usize> = fixed.iter().map(|name| (*name, 1)).collect();
        for column in &self.columns { *uses.entry(column.label.as_str()).or_default() += 1; }
        fixed.into_iter().map(str::to_owned).chain(self.parts.iter().flatten().map(|part| {
            let column = &self.columns[part.column];
            let name = if uses[column.label.as_str()] > 1 { format!("{} ({})", column.label, column.id) } else { column.label.clone() };
            safe_cell(if part.part == TablePart::Whole { name } else { format!("{name} [{}]", part.label) })
        })).collect()
    }

    /// 📋️ One submission as one row of the response table.
    pub fn row(&self, response: &FormsResponse) -> Vec<String> {
        let mut values: Vec<Option<&DslValue>> = vec![None; self.columns.len()];
        for answer in &response.answers {
            if let Some(&position) = self.index.get(&answer.question_id) { values[position] = Some(&answer.value); }
        }
        let matrix_values: Vec<Option<HashMap<&str, &DslValue>>> = values.iter().zip(&self.parts).map(|(value, parts)| match value {
            Some(DslValue::Object(entries)) if parts.first().is_some_and(|part| matches!(part.part, TablePart::Row(_))) => {
                let mut index = HashMap::with_capacity(entries.len());
                for (key, value) in entries { index.entry(key.as_str()).or_insert(value); }
                Some(index)
            }
            _ => None,
        }).collect();
        let mut row = vec![safe_cell(response.id.clone()), iso_timestamp(response.submitted_at)];
        if let Some(definition) = &self.scoring {
            let reached = score(definition, &response.answers);
            row.push(reached.as_ref().map_or_else(String::new, |reached| reached.points.to_string()));
            row.push(reached.map_or_else(String::new, |reached| reached.maximum.to_string()));
        }
        for part in self.parts.iter().flatten() {
            let column = &self.columns[part.column];
            let value = values[part.column].and_then(|value| match (&part.part, value) {
                (TablePart::Whole, value) => Some(value),
                (TablePart::Row(row), DslValue::Object(_)) => matrix_values[part.column].as_ref().and_then(|values| values.get(row.as_str()).copied()),
                (TablePart::Field(field), DslValue::Array(items)) => items.get(*field),
                _ => None,
            });
            row.push(value.map_or_else(String::new, |value| cell(column, value)));
        }
        row
    }
}

/// 📊️ The whole response table, header first.
pub fn response_rows(definition: &FormsDefinition, responses: &[FormsResponse]) -> Vec<Vec<String>> {
    let mut export = ResponseExport::new("xlsx", definition).expect("built-in response export format");
    loop {
        if let Some(ResponseExportOutput::Table(rows)) = export.advance(responses) { return rows; }
    }
}

fn csv_record(row: Vec<String>) -> String {
    let records = vec![CsvRecord { fields: row.into_iter().map(|value| CsvField { value, quoted: false }).collect() }];
    semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv_with(&CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: false, records }, "\r\n")
}

#[derive(Debug, PartialEq)]
pub enum ResponseExportOutput {
    Text(String),
    Table(Vec<Vec<String>>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ResponseExportFormat {
    Json,
    Csv,
    Xlsx,
}

/// 🧵️ A cancellable exporter folds one response per advance: first the columns, then the rows.
pub struct ResponseExport {
    format: ResponseExportFormat,
    table: ResponseTable,
    scanned: usize,
    written: Option<usize>,
    terminal: bool,
    output: String,
    rows: Vec<Vec<String>>,
}

impl ResponseExport {
    pub fn new(format: &str, definition: &FormsDefinition) -> Result<Self, String> {
        let format = match format {
            "json" => ResponseExportFormat::Json,
            "csv" => ResponseExportFormat::Csv,
            "xlsx" => ResponseExportFormat::Xlsx,
            _ => return Err("forms-export-format-invalid".into()),
        };
        Ok(Self { format, table: ResponseTable::new(definition), scanned: 0, written: None, terminal: false, output: String::new(), rows: Vec::new() })
    }

    pub fn work_items(responses: &[FormsResponse]) -> usize {
        responses.len().saturating_mul(2).saturating_add(2)
    }

    pub fn advance(&mut self, responses: &[FormsResponse]) -> Option<ResponseExportOutput> {
        if self.terminal { return None; }
        if self.format != ResponseExportFormat::Json {
            if let Some(response) = responses.get(self.scanned) {
                self.table.scan(response);
                self.scanned += 1;
                return None;
            }
        }
        let Some(written) = self.written else {
            match self.format {
                ResponseExportFormat::Json => self.output.push('['),
                ResponseExportFormat::Csv => self.output = format!("{BYTE_ORDER_MARK}{}", csv_record(self.table.header())),
                ResponseExportFormat::Xlsx => self.rows = vec![self.table.header()],
            }
            self.written = Some(0);
            return None;
        };
        let Some(response) = responses.get(written) else {
            self.terminal = true;
            return Some(match self.format {
                ResponseExportFormat::Json => {
                    self.output.push(']');
                    ResponseExportOutput::Text(std::mem::take(&mut self.output))
                }
                ResponseExportFormat::Csv => ResponseExportOutput::Text(std::mem::take(&mut self.output)),
                ResponseExportFormat::Xlsx => ResponseExportOutput::Table(std::mem::take(&mut self.rows)),
            });
        };
        match self.format {
            ResponseExportFormat::Json => {
                if written > 0 { self.output.push(','); }
                let mut record = semio_framework_pack_json::to_json_string(response);
                if let Some(reached) = self.table.scoring.as_ref().and_then(|definition| score(definition, &response.answers)) {
                    record.truncate(record.len() - 1);
                    record.push_str(&format!(",\"score\":{}}}", semio_framework_pack_json::to_json_string(&reached)));
                }
                self.output.push_str(&record);
            }
            ResponseExportFormat::Csv => self.output.push_str(&csv_record(self.table.row(response))),
            ResponseExportFormat::Xlsx => self.rows.push(self.table.row(response)),
        }
        self.written = Some(written + 1);
        None
    }

    pub fn cancel(&mut self) {
        self.output = String::new();
        self.rows = Vec::new();
        self.terminal = true;
    }

    pub fn is_empty(&self) -> bool { self.output.is_empty() && self.rows.is_empty() }
}

fn collect(definition: &FormsDefinition, responses: &[FormsResponse], format: &str) -> String {
    let mut export = ResponseExport::new(format, definition).expect("built-in response export format");
    loop {
        if let Some(ResponseExportOutput::Text(output)) = export.advance(responses) { return output; }
    }
}

/// 📋️ RFC 4180 records are encoded through the first-party CSV artifact.
pub fn export_responses_csv(definition: &FormsDefinition, responses: &[FormsResponse]) -> String { collect(definition, responses, "csv") }

/// 📦️ JSON retains response boundaries, including submissions with no answer fields.
pub fn export_responses_json(definition: &FormsDefinition, responses: &[FormsResponse]) -> String { collect(definition, responses, "json") }

/// 🗄️ One answer as a row of the normalized results child projection.
pub fn response_row(response: &FormsResponse, answer: &FormsAnswer) -> Vec<String> {
    vec![response.id.clone(), response.submitted_at.to_string(), response.definition_version.clone(), answer.question_id.clone(), answer.label.clone(), answer.kind.clone(), semio_framework_pack_json::to_json_string(&answer.value)]
}
