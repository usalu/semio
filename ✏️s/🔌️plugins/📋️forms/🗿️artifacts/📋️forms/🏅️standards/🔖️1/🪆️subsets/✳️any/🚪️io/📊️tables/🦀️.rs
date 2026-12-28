//! 📊️ The two forms tables and their files: the definition table (one row per question) and the responses table (one row per
//! response, one column per question). csv and tsv hold one table, xlsx both as two sheets, json and zip the whole document.
//! Importing merges by id into a base document, keeps everything a table does not carry and reports each unusable row.

use semio_framework::io_schema::{IoOutcome, IoResult};
use semio_framework::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_forms_forms_snapshot::schema::definition::FormsDefinition;
use semio_s_artifact_forms_forms_snapshot::schema::response::{FormsAnswer, FormsResponse};
use semio_s_artifact_forms_forms_snapshot::{forms_snapshot_with_state, FormQuestion, FormStep, FormsSnapshot, FORMS_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_csv::{CsvField, CsvRecord, CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::{build_text_xlsx, text_sheets, XlsxTextSheet};
use std::collections::{HashMap, HashSet};

pub const DEFINITION_COLUMNS: [&str; 25] = ["stepId", "stepTitle", "stepDescription", "id", "kind", "label", "description", "required", "placeholder", "default", "min", "max", "step", "unit", "text", "options", "fields", "schema", "src", "accept", "exampleId", "params", "condition", "expression", "score"];
pub const RESPONSE_COLUMNS: [&str; 3] = ["responseId", "submittedAt", "definitionVersion"];
/// 💯️ Written after the fixed columns when the form scores a question; reading a table ignores them.
pub const SCORE_COLUMNS: [&str; 2] = ["score", "maximumScore"];
pub const DEFINITION_SHEET: &str = "Questions";
pub const RESPONSES_SHEET: &str = "Responses";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableKind {
    Definition,
    Responses,
}

impl TableKind {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "definition" => Some(Self::Definition),
            "responses" => Some(Self::Responses),
            _ => None,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Definition => "definition",
            Self::Responses => "responses",
        }
    }
}

/// 🚨️ One thing a file or table could not carry, in English and German.
#[derive(Clone, Debug, PartialEq)]
pub struct TableIssue {
    pub en: String,
    pub de: String,
}

impl TableIssue {
    fn new(en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { en: en.into(), de: de.into() }
    }
    fn row(sheet: &str, row: usize, en: impl std::fmt::Display, de: impl std::fmt::Display) -> Self {
        let place = if sheet.is_empty() { String::new() } else { format!("{sheet}, ") };
        Self::new(format!("{place}row {row}: {en}"), format!("{place}Zeile {row}: {de}"))
    }
}

/// 📥️ The document a file asks for: the merged title and steps, the responses it adds and what it could not use.
#[derive(Clone, Debug, PartialEq)]
pub struct Merged {
    pub title: Option<String>,
    pub steps: Vec<FormStep>,
    pub responses: Vec<FormsResponse>,
    pub issues: Vec<TableIssue>,
}

impl Merged {
    fn unchanged(base: &FormsSnapshot) -> Self {
        Self { title: base.title.clone(), steps: base.definition.steps.clone(), responses: Vec::new(), issues: Vec::new() }
    }
}

/// 📤️ One exported file.
#[derive(Clone, Debug, PartialEq)]
pub struct TableFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

fn textual(kind: &str) -> bool {
    matches!(kind, "text" | "longText" | "date" | "color" | "single")
}

fn json<T: ToValue>(value: Option<&T>) -> String {
    value.map(to_json_string).unwrap_or_default()
}

fn parse_json<T: FromValue>(cell: &str) -> Result<Option<T>, ()> {
    if cell.is_empty() { Ok(None) } else { from_json_str::<T>(cell, JsonMemberPolicy::Reject).map(Some).map_err(|_| ()) }
}

/// ✍️ A typed answer or default as a cell: plain text for the textual kinds, JSON for everything else.
pub fn value_cell(value: &DslValue, kind: &str) -> String {
    match value {
        DslValue::String(text) if textual(kind) && !(text.is_empty() || text == "null" || text.starts_with('"')) => text.clone(),
        value => to_json_string(value),
    }
}

/// 📖️ The inverse of [`value_cell`]; an empty cell is no value.
pub fn cell_value(cell: &str, kind: &str) -> Option<DslValue> {
    if cell.is_empty() {
        return None;
    }
    let parsed = || from_json_str::<DslValue>(cell, JsonMemberPolicy::Reject).ok();
    let value = if textual(kind) {
        match cell {
            "null" => Some(DslValue::Null),
            quoted if quoted.starts_with('"') => parsed().filter(|value| matches!(value, DslValue::String(_))),
            _ => None,
        }
    } else if kind == "boolean" && (cell.eq_ignore_ascii_case("true") || cell.eq_ignore_ascii_case("false")) {
        Some(DslValue::Bool(cell.eq_ignore_ascii_case("true")))
    } else {
        parsed()
    };
    Some(value.unwrap_or_else(|| DslValue::String(cell.to_string())))
}

fn question_cell(question: &FormQuestion, column: &str) -> String {
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let number = |value: Option<f64>| value.map(|value| value.to_string()).unwrap_or_default();
    match column {
        "id" => question.id.clone(),
        "kind" => question.kind.clone(),
        "label" => question.label.clone(),
        "description" => text(&question.description),
        "required" => question.required.map(|value| value.to_string()).unwrap_or_default(),
        "placeholder" => text(&question.placeholder),
        "default" => question.default.as_ref().map(|value| value_cell(value, &question.kind)).unwrap_or_default(),
        "min" => number(question.min),
        "max" => number(question.max),
        "step" => number(question.step),
        "unit" => text(&question.unit),
        "text" => text(&question.text),
        "options" => json(question.options.as_ref()),
        "fields" => json(question.fields.as_ref()),
        "schema" => text(&question.schema),
        "src" => text(&question.src),
        "accept" => text(&question.accept),
        "exampleId" => text(&question.example_id),
        "params" => json(question.params.as_ref()),
        "condition" => json(question.condition.as_ref()),
        "expression" => json(question.expression.as_ref()),
        "score" => json(question.score.as_ref()),
        _ => String::new(),
    }
}

fn set_question_cell(question: &mut FormQuestion, column: &str, cell: &str) -> Result<(), ()> {
    let text = || (!cell.is_empty()).then(|| cell.to_string());
    let number = || if cell.is_empty() { Ok(None) } else { cell.trim().parse::<f64>().map(Some).map_err(|_| ()) };
    match column {
        "kind" => question.kind = cell.to_string(),
        "label" => question.label = cell.to_string(),
        "description" => question.description = text(),
        "required" => {
            question.required = match cell.trim().to_ascii_lowercase().as_str() {
                "" => None,
                "true" => Some(true),
                "false" => Some(false),
                _ => return Err(()),
            }
        }
        "placeholder" => question.placeholder = text(),
        "default" => question.default = cell_value(cell, &question.kind),
        "min" => question.min = number()?,
        "max" => question.max = number()?,
        "step" => question.step = number()?,
        "unit" => question.unit = text(),
        "text" => question.text = text(),
        "options" => question.options = parse_json(cell)?,
        "fields" => question.fields = parse_json(cell)?,
        "schema" => question.schema = text(),
        "src" => question.src = text(),
        "accept" => question.accept = text(),
        "exampleId" => question.example_id = text(),
        "params" => question.params = parse_json(cell)?,
        "condition" => question.condition = parse_json(cell)?,
        "expression" => question.expression = parse_json(cell)?,
        "score" => question.score = parse_json(cell)?,
        _ => {}
    }
    Ok(())
}

fn blank_question(id: &str) -> FormQuestion {
    FormQuestion { id: id.to_string(), label: String::new(), kind: String::new(), description: None, required: None, placeholder: None, default: None, min: None, max: None, step: None, unit: None, text: None, options: None, fields: None, schema: None, src: None, accept: None, example_id: None, params: None, condition: None, rules: None, appearance: None, allow_other: None, rows: None, alt: None, expression: None, score: None }
}

fn runs_as_formula(cell: &str) -> bool {
    cell.trim_start_matches('\'').starts_with(['=', '+', '-', '@', '\t', '\r']) && !cell.parse::<f64>().is_ok_and(f64::is_finite)
}

/// 🛡️ Prefixes an apostrophe to a cell a spreadsheet would run as a formula; [`unguard_cell`] reverses it exactly.
pub fn guard_cell(cell: String) -> String {
    if runs_as_formula(&cell) { format!("'{cell}") } else { cell }
}

/// 🔓️ The cell as it was before [`guard_cell`].
pub fn unguard_cell(cell: &str) -> &str {
    match cell.strip_prefix('\'') {
        Some(rest) if runs_as_formula(rest) => rest,
        _ => cell,
    }
}

fn guarded(rows: Vec<Vec<String>>) -> Vec<Vec<String>> {
    rows.into_iter().map(|row| row.into_iter().map(guard_cell).collect()).collect()
}

/// 📋️ The definition table, header first: one row per question in form order, and one row without an id per step that has none.
pub fn definition_rows(snapshot: &FormsSnapshot) -> Vec<Vec<String>> {
    let mut rows = vec![DEFINITION_COLUMNS.map(str::to_string).to_vec()];
    for step in &snapshot.definition.steps {
        let row = |question: Option<&FormQuestion>| {
            DEFINITION_COLUMNS
                .iter()
                .map(|column| match *column {
                    "stepId" => step.id.clone(),
                    "stepTitle" => step.title.clone(),
                    "stepDescription" => step.description.clone().unwrap_or_default(),
                    column => question.map(|question| question_cell(question, column)).unwrap_or_default(),
                })
                .collect::<Vec<_>>()
        };
        if step.blocks.is_empty() {
            rows.push(row(None));
        }
        rows.extend(step.blocks.iter().map(|question| row(Some(question))));
    }
    guarded(rows)
}

fn answer_column(id: &str) -> String {
    if RESPONSE_COLUMNS.contains(&id) || SCORE_COLUMNS.contains(&id) || id.starts_with("answer:") { format!("answer:{id}") } else { id.to_string() }
}

fn column_question(column: &str) -> &str {
    column.strip_prefix("answer:").unwrap_or(column)
}

fn questions(steps: &[FormStep]) -> impl Iterator<Item = &FormQuestion> {
    steps.iter().flat_map(|step| &step.blocks)
}

/// 🗝️ Preserves the first stored answer for each question named in a response.
fn first_answers(response: &FormsResponse) -> HashMap<&str, &FormsAnswer> {
    let mut answers = HashMap::with_capacity(response.answers.len());
    for answer in &response.answers {
        answers.entry(answer.question_id.as_str()).or_insert(answer);
    }
    answers
}

/// 🗂️ The answerable questions of the form, then every question only stored answers still name.
fn answer_ids(snapshot: &FormsSnapshot) -> Vec<String> {
    let mut seen = HashSet::new();
    let current = questions(&snapshot.definition.steps).filter(|question| !matches!(question.kind.as_str(), "note" | "image")).map(|question| &question.id);
    let stored = snapshot.responses.iter().flat_map(|response| response.answers.iter().map(|answer| &answer.question_id));
    current.chain(stored).filter(|id| seen.insert(id.as_str())).cloned().collect()
}

/// 📨️ The responses table, header first, and what one column per question cannot keep of each submission.
pub fn response_table(snapshot: &FormsSnapshot) -> (Vec<Vec<String>>, Vec<TableIssue>) {
    let ids = answer_ids(snapshot);
    let current: HashMap<&str, &FormQuestion> = questions(&snapshot.definition.steps).map(|question| (question.id.as_str(), question)).collect();
    let scored = questions(&snapshot.definition.steps).any(|question| question.score.is_some());
    let fixed = RESPONSE_COLUMNS.iter().chain(SCORE_COLUMNS.iter().filter(|_| scored));
    let mut rows = vec![fixed.map(|column| (*column).to_string()).chain(ids.iter().map(|id| answer_column(id))).collect::<Vec<_>>()];
    let mut issues = Vec::new();
    for response in &snapshot.responses {
        let answers = first_answers(response);
        let mut row = vec![response.id.clone(), response.submitted_at.to_string(), response.definition_version.clone()];
        if scored {
            let reached = crate::schema::response::report::scoring::score(&snapshot.definition, &response.answers);
            row.push(reached.as_ref().map_or_else(String::new, |reached| reached.points.to_string()));
            row.push(reached.map_or_else(String::new, |reached| reached.maximum.to_string()));
        }
        for id in &ids {
            let Some(answer) = answers.get(id.as_str()) else {
                row.push(String::new());
                continue;
            };
            if current.get(id.as_str()).is_none_or(|question| question.label != answer.label || question.kind != answer.kind) {
                issues.push(TableIssue::row("", rows.len() + 1, format!("the label and kind of \"{id}\" as submitted are not in the table"), format!("Beschriftung und Art von \"{id}\" zum Absendezeitpunkt stehen nicht in der Tabelle")));
            }
            let cell = value_cell(&answer.value, &answer.kind);
            if cell_value(&cell, &answer.kind).as_ref() != Some(&answer.value) {
                issues.push(TableIssue::row("", rows.len() + 1, format!("the answer to \"{id}\" does not read back exactly"), format!("die Antwort auf \"{id}\" lässt sich nicht exakt zurücklesen")));
            }
            row.push(cell);
        }
        rows.push(row);
    }
    (guarded(rows), issues)
}

struct Header<'a> {
    columns: Vec<&'a str>,
}

impl<'a> Header<'a> {
    fn cell<'r>(&self, row: &'r [String], column: &str) -> Option<&'r str> {
        self.columns.iter().position(|name| *name == column).map(|index| row.get(index).map_or("", String::as_str))
    }
}

fn detect(columns: &[&str]) -> Option<TableKind> {
    if columns.contains(&"responseId") {
        Some(TableKind::Responses)
    } else if columns.contains(&"id") && (columns.contains(&"stepId") || columns.contains(&"kind")) {
        Some(TableKind::Definition)
    } else {
        None
    }
}

fn move_into_order(current: &mut [String], wanted: &[String]) {
    let listed: HashSet<&String> = wanted.iter().collect();
    let mut order = wanted.iter().filter(|id| current.contains(id)).cloned().collect::<Vec<_>>().into_iter();
    for id in current.iter_mut().filter(|id| listed.contains(&**id)) {
        if let Some(next) = order.next() {
            *id = next;
        }
    }
}

fn reorder<T: Clone>(items: &mut Vec<T>, id: impl Fn(&T) -> &str, wanted: &[String]) {
    let mut ids: Vec<String> = items.iter().map(|item| id(item).to_string()).collect();
    move_into_order(&mut ids, wanted);
    *items = ids.iter().filter_map(|wanted| items.iter().find(|item| id(item) == wanted).cloned()).collect();
}

fn merge_definition(merged: &mut Merged, sheet: &str, header: &Header<'_>, rows: &[Vec<String>]) {
    let mut seen_questions = HashSet::new();
    let mut step_rows: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
    let mut step_order = Vec::new();
    let mut question_order: HashMap<String, Vec<String>> = HashMap::new();
    for (index, row) in rows.iter().enumerate() {
        let number = index + 2;
        if row.iter().all(String::is_empty) {
            continue;
        }
        let mut refuse = |en: String, de: String| merged.issues.push(TableIssue::row(sheet, number, en, de));
        let id = header.cell(row, "id").unwrap_or_default().to_string();
        let found = merged.steps.iter().find_map(|step| step.blocks.iter().find(|question| question.id == id).map(|question| (step.id.clone(), question.clone())));
        let step_id = match header.cell(row, "stepId").filter(|value| !value.is_empty()) {
            Some(step_id) => step_id.to_string(),
            None => match &found {
                Some((step_id, _)) => step_id.clone(),
                None => {
                    refuse("stepId is empty".into(), "stepId ist leer".into());
                    continue;
                }
            },
        };
        let question = if id.is_empty() {
            None
        } else {
            if !seen_questions.insert(id.clone()) {
                refuse(format!("id \"{id}\" is already used above"), format!("id \"{id}\" wurde bereits verwendet"));
                continue;
            }
            let mut question = found.as_ref().map_or_else(|| blank_question(&id), |(_, question)| question.clone());
            let mut bad = None;
            for column in DEFINITION_COLUMNS.iter().skip(4) {
                let Some(cell) = header.cell(row, column) else { continue };
                if cell != question_cell(&question, column) && set_question_cell(&mut question, column, cell).is_err() {
                    bad = Some(*column);
                    break;
                }
            }
            if let Some(column) = bad {
                refuse(format!("\"{column}\" cannot be read"), format!("\"{column}\" ist nicht lesbar"));
                continue;
            }
            let probe = FormsDefinition { steps: vec![FormStep { id: step_id.clone(), title: String::new(), description: None, blocks: vec![question.clone()], condition: None }], ..Default::default() };
            if let Err(error) = probe.validate() {
                refuse(format!("{error}"), format!("ungültige Frage ({error})"));
                continue;
            }
            Some(question)
        };
        let title = header.cell(row, "stepTitle").map(str::to_string);
        let description = header.cell(row, "stepDescription").map(str::to_string);
        match step_rows.get(&step_id) {
            Some(first) if *first != (title.clone(), description.clone()) => refuse(format!("title or description of step \"{step_id}\" differs from its first row, which is kept"), format!("Titel oder Beschreibung von Schritt \"{step_id}\" weicht von seiner ersten Zeile ab, die gilt")),
            Some(_) => {}
            None => {
                step_rows.insert(step_id.clone(), (title, description));
                step_order.push(step_id.clone());
            }
        }
        if !merged.steps.iter().any(|step| step.id == step_id) {
            merged.steps.push(FormStep { id: step_id.clone(), title: String::new(), description: None, blocks: Vec::new(), condition: None });
        }
        let Some(question) = question else { continue };
        question_order.entry(step_id.clone()).or_default().push(question.id.clone());
        match found {
            Some((from, _)) if from == step_id => {
                if let Some(existing) = merged.steps.iter_mut().flat_map(|step| &mut step.blocks).find(|existing| existing.id == question.id) {
                    *existing = question;
                }
            }
            _ => {
                for step in &mut merged.steps {
                    step.blocks.retain(|existing| existing.id != question.id);
                    if step.id == step_id {
                        step.blocks.push(question.clone());
                    }
                }
            }
        }
    }
    for step in &mut merged.steps {
        if let Some((title, description)) = step_rows.get(&step.id) {
            if let Some(title) = title {
                step.title.clone_from(title);
            }
            if let Some(description) = description {
                if step.description.as_deref().unwrap_or_default() != description {
                    step.description = (!description.is_empty()).then(|| description.clone());
                }
            }
        }
        if let Some(wanted) = question_order.get(&step.id) {
            reorder(&mut step.blocks, |question| &question.id, wanted);
        }
    }
    reorder(&mut merged.steps, |step| &step.id, &step_order);
}

fn merge_responses(merged: &mut Merged, base: &FormsSnapshot, sheet: &str, header: &Header<'_>, rows: &[Vec<String>]) {
    let known: HashMap<&str, (&str, &str)> = base
        .responses
        .iter()
        .flat_map(|response| response.answers.iter().map(|answer| (answer.question_id.as_str(), (answer.label.as_str(), answer.kind.as_str()))))
        .chain(questions(&merged.steps).map(|question| (question.id.as_str(), (question.label.as_str(), question.kind.as_str()))))
        .collect();
    let answer_columns: Vec<(usize, &str)> = header.columns.iter().enumerate().filter(|(_, column)| !RESPONSE_COLUMNS.contains(column) && !SCORE_COLUMNS.contains(column)).map(|(index, column)| (index, column_question(column))).collect();
    for (_, id) in answer_columns.iter().filter(|(_, id)| !known.contains_key(*id)) {
        merged.issues.push(TableIssue::row(sheet, 1, format!("unknown column \"{id}\" is ignored"), format!("unbekannte Spalte \"{id}\" wird ignoriert")));
    }
    let mut held = HashMap::new();
    for response in &base.responses { held.entry(response.id.as_str()).or_insert(response); }
    let mut seen = HashSet::new();
    for (index, row) in rows.iter().enumerate() {
        let number = index + 2;
        if row.iter().all(String::is_empty) {
            continue;
        }
        let mut refuse = |en: String, de: String| merged.issues.push(TableIssue::row(sheet, number, en, de));
        let id = header.cell(row, "responseId").unwrap_or_default().to_string();
        if id.is_empty() {
            refuse("responseId is empty".into(), "responseId ist leer".into());
            continue;
        }
        if !seen.insert(id.clone()) {
            refuse(format!("responseId \"{id}\" is already used above"), format!("responseId \"{id}\" wurde bereits verwendet"));
            continue;
        }
        if let Some(existing) = held.get(id.as_str()) {
            let same = header.cell(row, "submittedAt").is_none_or(|cell| cell == existing.submitted_at.to_string())
                && header.cell(row, "definitionVersion").is_none_or(|cell| cell == existing.definition_version)
                && {
                    let answers = first_answers(existing);
                    answer_columns.iter().filter(|(_, question)| known.contains_key(*question)).all(|(column, question)| {
                        let cell = row.get(*column).map_or("", String::as_str);
                        cell == answers.get(*question).map(|answer| value_cell(&answer.value, &answer.kind)).unwrap_or_default()
                    })
                };
            if !same {
                refuse(format!("response \"{id}\" already exists with other values; submissions are immutable"), format!("Antwort \"{id}\" existiert bereits mit anderen Werten; Einsendungen sind unveränderlich"));
            }
            continue;
        }
        let Some(submitted_at) = header.cell(row, "submittedAt").and_then(|cell| cell.trim().parse::<u64>().ok()) else {
            refuse("submittedAt must be a whole number of milliseconds".into(), "submittedAt muss eine ganze Zahl von Millisekunden sein".into());
            continue;
        };
        let definition_version = header.cell(row, "definitionVersion").filter(|value| !value.is_empty()).unwrap_or(&base.version).to_string();
        let answers = answer_columns
            .iter()
            .filter_map(|(column, question)| {
                let (label, kind) = known.get(*question)?;
                let value = cell_value(row.get(*column).map_or("", String::as_str), kind)?;
                Some(FormsAnswer { question_id: (*question).to_string(), label: (*label).to_owned(), kind: (*kind).to_owned(), value })
            })
            .collect();
        let response = FormsResponse { id, submitted_at, definition_version, answers };
        match response.validate() {
            Ok(()) => merged.responses.push(response),
            Err(error) => refuse(error.clone(), format!("ungültige Antwort ({error})")),
        }
    }
}

/// 🔀️ Merges named grids into `base`, the definition before the responses that refer to it.
pub fn merge_grids(base: &FormsSnapshot, grids: &[(String, Vec<Vec<String>>)]) -> Merged {
    let mut merged = Merged::unchanged(base);
    let mut tables = Vec::new();
    let grids: Vec<(String, Vec<Vec<String>>)> = grids.iter().map(|(sheet, rows)| (sheet.clone(), rows.iter().map(|row| row.iter().map(|cell| unguard_cell(cell).to_string()).collect()).collect())).collect();
    for (sheet, rows) in &grids {
        let Some((first, rows)) = rows.split_first() else { continue };
        let columns: Vec<&str> = first.iter().map(|name| name.trim_start_matches('\u{feff}').trim()).collect();
        match detect(&columns) {
            Some(kind) => tables.push((kind, sheet.as_str(), Header { columns }, rows)),
            None => merged.issues.push(TableIssue::row(sheet, 1, "the header is neither the definition table (stepId, id, kind) nor the responses table (responseId)", "die Kopfzeile ist weder die Definitionstabelle (stepId, id, kind) noch die Antworttabelle (responseId)")),
        }
    }
    tables.sort_by_key(|(kind, ..)| *kind == TableKind::Responses);
    for (kind, sheet, header, rows) in tables {
        match kind {
            TableKind::Definition => {
                for column in header.columns.iter().filter(|column| !column.is_empty() && !DEFINITION_COLUMNS.contains(column)) {
                    merged.issues.push(TableIssue::row(sheet, 1, format!("unknown column \"{column}\" is ignored"), format!("unbekannte Spalte \"{column}\" wird ignoriert")));
                }
                if header.columns.contains(&"id") {
                    merge_definition(&mut merged, sheet, &header, rows);
                } else {
                    merged.issues.push(TableIssue::row(sheet, 1, "the column \"id\" is missing", "die Spalte \"id\" fehlt"));
                }
            }
            TableKind::Responses => merge_responses(&mut merged, base, sheet, &header, rows),
        }
    }
    merged
}

/// 🔀️ Merges a whole document into `base`: every question attribute and the title, then the responses it does not have yet.
pub fn merge_snapshot(base: &FormsSnapshot, other: &FormsSnapshot) -> Merged {
    let mut merged = merge_grids(base, &[(String::new(), definition_rows(other))]);
    for step in &mut merged.steps {
        if let Some(source) = other.definition.steps.iter().find(|source| source.id == step.id) {
            step.title.clone_from(&source.title);
            step.description.clone_from(&source.description);
        }
        for question in &mut step.blocks {
            if let Some(source) = questions(&other.definition.steps).find(|source| source.id == question.id) {
                question.clone_from(source);
            }
        }
    }
    if other.title.is_some() {
        merged.title.clone_from(&other.title);
    }
    merge_submissions(&mut merged, base, &other.responses);
    merged
}

/// 🔀️ Adds the submissions `base` does not hold; a held identity is never added twice and never overwritten.
fn merge_submissions(merged: &mut Merged, base: &FormsSnapshot, incoming: &[FormsResponse]) {
    enum Location { Held(usize), Added(usize) }
    let mut known = HashMap::new();
    for (index, response) in base.responses.iter().enumerate() {
        known.entry(response.id.clone()).or_insert(Location::Held(index));
    }
    for (index, response) in merged.responses.iter().enumerate() {
        known.entry(response.id.clone()).or_insert(Location::Added(index));
    }
    for response in incoming {
        let existing = match known.get(&response.id) {
            Some(Location::Held(index)) => Some(&base.responses[*index]),
            Some(Location::Added(index)) => Some(&merged.responses[*index]),
            None => None,
        };
        match existing {
            None => {
                known.insert(response.id.clone(), Location::Added(merged.responses.len()));
                merged.responses.push(response.clone());
            }
            Some(existing) if existing == response => {}
            Some(_) => merged.issues.push(TableIssue::new(format!("response \"{}\" already exists with other values; submissions are immutable", response.id), format!("Antwort \"{}\" existiert bereits mit anderen Werten; Einsendungen sind unveränderlich", response.id))),
        }
    }
}

/// 📨️ The submissions of an answer file a respondent sent (`forms.answers`); `None` for any other document. An answer file
/// never changes the design.
pub fn answer_file(text: &str) -> Option<Result<Vec<FormsResponse>, TableIssue>> {
    let document = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(text, JsonMemberPolicy::Reject).ok()?);
    let entries = document.as_object()?;
    let member = |name: &str| entries.iter().find(|(key, _)| key == name).map(|(_, value)| value);
    if member("schema").and_then(DslValue::as_str) != Some("forms.answers") { return None; }
    let responses = match member("responses") {
        Some(DslValue::Array(items)) if entries.len() == 2 => items.iter().map(|item| FormsResponse::from_value(item.clone()).ok().filter(|response| response.validate().is_ok())).collect::<Option<Vec<_>>>(),
        _ => None,
    };
    Some(responses.ok_or_else(|| unreadable("json", "the answer file holds an invalid response")))
}

/// ⚠️ A lossy hop's note in the io-mechanism's own diagnostic shape.
pub fn warning(message: String) -> Diagnostic {
    Diagnostic { code: FaultCode::new("forms.table"), severity: Severity::Warning, span: TextSpan::default(), message, expected: None, scope: FaultScope::default() }
}

/// 🏗️ The form an imported file describes on its own, for the document-producing io entries.
pub fn imported_snapshot(merged: Merged) -> IoResult<FormsSnapshot> {
    let mut snapshot = forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), merged.title, &merged.steps);
    snapshot.responses = merged.responses;
    Ok(IoOutcome { value: snapshot, diagnostics: merged.issues.into_iter().map(|issue| warning(issue.en)).collect() })
}

fn csv_grid(text: &str) -> Vec<Vec<String>> {
    semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with(text.trim_start_matches('\u{feff}'), false).records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect()
}

fn tsv_grid(text: &str) -> Vec<Vec<String>> {
    semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::decode_tsv(text.trim_start_matches('\u{feff}')).records
}

fn unreadable(format: &str, detail: impl std::fmt::Display) -> TableIssue {
    TableIssue::new(format!("the {format} file cannot be read: {detail}"), format!("die {format}-Datei ist nicht lesbar: {detail}"))
}


/// 📋️ Whether a filename names one of the retained delimited readers.
pub fn is_delimited_table(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("csv") || extension.eq_ignore_ascii_case("tsv"))
}

/// 📐️ A UTF-8 suffix that retains the complete original input.
struct DelimitedText { source: String, start: usize }
impl AsRef<str> for DelimitedText {
    fn as_ref(&self) -> &str { &self.source[self.start..] }
}

struct PendingTsvField { at: usize, end: usize, scalar: Option<usize>, value: String }

enum DelimitedParser {
    Csv {
        cursor: semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::CsvRecordCursor<'static>,
        records: std::vec::IntoIter<CsvRecord>,
        fields: Option<std::vec::IntoIter<CsvField>>,
        row: Vec<String>,
        parsed: bool,
    },
    Tsv {
        cursor: semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::TsvCursor<DelimitedText>,
        field: Option<PendingTsvField>,
        row: Vec<String>,
    },
}

/// 🧵️ Stages delimited rows over granted parser, field and row work before one final merge.
pub struct DelimitedTableReader {
    parser: Option<DelimitedParser>,
    rows: Vec<Vec<String>>,
    complete: bool,
}

impl DelimitedTableReader {
    /// 📥️ Takes a UTF-8 CSV or TSV file without copying its decoded text.
    pub fn new(name: &str, bytes: Vec<u8>) -> Result<Self, TableIssue> {
        use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::{CsvParseInput, CsvRecordCursor};
        use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::TsvCursor;
        let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
        if extension != "csv" && extension != "tsv" { return Err(unreadable(&extension, "not a delimited table")); }
        let text = String::from_utf8(bytes).map_err(|error| unreadable(&extension, error.utf8_error()))?;
        let start = text.len() - text.trim_start_matches('\u{feff}').len();
        let parser = if extension == "csv" {
            let end = text.len();
            let cursor = CsvRecordCursor::new_range(CsvParseInput::Owned(text), start..end, end).map_err(|_| unreadable("csv", "invalid input range"))?;
            DelimitedParser::Csv { cursor, records: Vec::new().into_iter(), fields: None, row: Vec::new(), parsed: false }
        } else {
            DelimitedParser::Tsv { cursor: TsvCursor::new(DelimitedText { source: text, start }), field: None, row: Vec::new() }
        };
        Ok(Self { parser: Some(parser), rows: Vec::new(), complete: false })
    }

    /// ⏭️ Advances parser and row assembly by no more than the supplied logical work grant.
    pub fn advance(&mut self, grant: usize) -> Result<bool, TableIssue> {
        use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::CsvCursorState;
        use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::TsvCursorEvent;
        if self.complete { return Ok(true); }
        let Some(parser) = self.parser.as_mut() else { return Err(unreadable("table", "reader cancelled")); };
        let mut remaining = grant;
        while remaining > 0 {
            match parser {
                DelimitedParser::Csv { cursor, records, fields, row, parsed } => {
                    if let Some(items) = fields {
                        if let Some(field) = items.next() { row.push(field.value); }
                        else { self.rows.push(std::mem::take(row)); *fields = None; }
                        remaining -= 1;
                    } else if let Some(record) = records.next() {
                        *fields = Some(record.fields.into_iter());
                        remaining -= 1;
                    } else if *parsed {
                        self.complete = true;
                        return Ok(true);
                    } else {
                        let before = cursor.consumed();
                        let state = cursor.advance(remaining);
                        let consumed = cursor.consumed() - before;
                        remaining -= consumed.max(1);
                        *records = cursor.take_records().into_iter();
                        *parsed = state == CsvCursorState::Complete;
                        if state == CsvCursorState::Cancelled { return Err(unreadable("csv", "reader cancelled")); }
                    }
                }
                DelimitedParser::Tsv { cursor, field, row } => {
                    if let Some(pending) = field {
                        if pending.at == pending.end {
                            row.push(std::mem::take(&mut pending.value));
                            *field = None;
                            remaining -= 1;
                            continue;
                        }
                        let source = cursor.source();
                        let byte = source.as_bytes()[pending.at];
                        if byte.is_ascii() { pending.value.push(char::from(byte)); }
                        else { pending.scalar.get_or_insert(pending.at); }
                        pending.at += 1;
                        if let Some(start) = pending.scalar {
                            if source.is_char_boundary(pending.at) {
                                pending.value.push_str(&source[start..pending.at]);
                                pending.scalar = None;
                            }
                        }
                        remaining -= 1;
                        continue;
                    }
                    let step = cursor.advance(remaining);
                    if step.work == 0 { return Err(unreadable("tsv", "reader made no progress")); }
                    remaining -= step.work;
                    match step.event {
                        Some(TsvCursorEvent::Field { start, end }) => *field = Some(PendingTsvField { at: start, end, scalar: None, value: String::new() }),
                        Some(TsvCursorEvent::Row) => self.rows.push(std::mem::take(row)),
                        Some(TsvCursorEvent::End { .. }) => { self.complete = true; return Ok(true); }
                        None => {}
                    }
                }
            }
        }
        Ok(false)
    }

    /// 🛑️ Discards all staged rows before publication.
    pub fn cancel(&mut self) {
        self.parser = None;
        self.rows.clear();
        self.complete = false;
    }

    /// 📦️ Performs the unchanged merge after every row has been staged.
    pub fn finish(self, base: &FormsSnapshot) -> Result<Merged, TableIssue> {
        if !self.complete { return Err(unreadable("table", "reader is not complete")); }
        Ok(merge_grids(base, &[(String::new(), self.rows)]))
    }
}

/// 📥️ Merges the file `name` into `base`, choosing the format by its extension.
pub fn import_file(base: &FormsSnapshot, name: &str, bytes: &[u8]) -> Result<Merged, TableIssue> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
    let text = || std::str::from_utf8(bytes).map_err(|error| unreadable(&extension, error));
    Ok(match extension.as_str() {
        "csv" => merge_grids(base, &[(String::new(), csv_grid(text()?))]),
        "tsv" => merge_grids(base, &[(String::new(), tsv_grid(text()?))]),
        "xlsx" => {
            let workbook = semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).map_err(|error| unreadable("xlsx", error))?;
            let workbook = workbook.project_workbook().map_err(|error| unreadable("xlsx", error))?;
            let grids: Vec<_> = text_sheets(&workbook).into_iter().map(|sheet| (sheet.name, sheet.rows)).collect();
            merge_grids(base, &grids)
        }
        "json" => match answer_file(text()?) {
            Some(responses) => {
                let mut merged = Merged::unchanged(base);
                merge_submissions(&mut merged, base, &responses?);
                merged
            }
            None => merge_snapshot(base, &from_json_str::<FormsSnapshot>(text()?, JsonMemberPolicy::Reject).map_err(|error| unreadable("json", error.into_message()))?),
        },
        "zip" => {
            use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip, document_archive_member};
            let archive = decode_zip(bytes).map_err(|error| unreadable("zip", error))?;
            let member = document_archive_member::<FormsSnapshot>();
            let entry = archive.entries.iter().find(|entry| entry.name == member).ok_or_else(|| unreadable("zip", &member))?;
            let document = std::str::from_utf8(&entry.data).map_err(|error| unreadable("zip", error))?;
            merge_snapshot(base, &<FormsSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(document).map_err(|error| unreadable("zip", error.message))?)
        }
        _ => return Err(TableIssue::new(format!("\"{name}\" is not a csv, tsv, xlsx, json or zip file"), format!("\"{name}\" ist keine csv-, tsv-, xlsx-, json- oder zip-Datei"))),
    })
}

fn encode_row(format: &str, mut row: Vec<String>, number: usize, issues: &mut Vec<TableIssue>) -> String {
    if format == "csv" {
        let records = vec![CsvRecord { fields: row.into_iter().map(|value| CsvField { value, quoted: false }).collect() }];
        return semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv_with(&CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: false, records }, "\r\n");
    }
    for cell in &mut row {
        if cell.contains(['\t', '\n', '\r']) {
            *cell = cell.replace(['\t', '\n', '\r'], " ");
            issues.push(TableIssue::row("", number, "tsv cannot hold tabs or line breaks; they became spaces", "tsv kann keine Tabulatoren oder Zeilenumbrüche enthalten; sie wurden zu Leerzeichen"));
        }
    }
    row.join("\t") + "\n"
}

/// 🧵️ A cancellable export: csv and tsv advance one row per step, the whole-document formats finish in one.
pub struct TableExport {
    format: String,
    table: TableKind,
    rows: Option<std::vec::IntoIter<Vec<String>>>,
    number: usize,
    output: String,
    issues: Vec<TableIssue>,
}

impl TableExport {
    pub fn new(format: &str, table: Option<&str>) -> Result<Self, TableIssue> {
        let table = table.map_or(Some(TableKind::Definition), TableKind::parse);
        match (format, table) {
            ("csv" | "tsv" | "xlsx" | "json" | "zip", Some(table)) => Ok(Self { format: format.to_string(), table, rows: None, number: 0, output: String::new(), issues: Vec::new() }),
            _ => Err(TableIssue::new("unknown export format or table", "unbekanntes Exportformat oder unbekannte Tabelle")),
        }
    }

    pub fn work_items(snapshot: &FormsSnapshot) -> usize {
        questions(&snapshot.definition.steps).count() + snapshot.definition.steps.len() + snapshot.responses.len() + 3
    }

    pub fn cancel(&mut self) {
        self.rows = None;
        self.output = String::new();
        self.issues = Vec::new();
    }

    pub fn is_empty(&self) -> bool {
        self.output.is_empty()
    }

    pub fn advance(&mut self, snapshot: &FormsSnapshot) -> Result<Option<(TableFile, Vec<TableIssue>)>, TableIssue> {
        if !matches!(self.format.as_str(), "csv" | "tsv") {
            return self.document(snapshot).map(Some);
        }
        let Some(rows) = &mut self.rows else {
            let rows = match self.table {
                TableKind::Definition => definition_rows(snapshot),
                TableKind::Responses => {
                    let (rows, issues) = response_table(snapshot);
                    self.issues.extend(issues);
                    rows
                }
            };
            self.rows = Some(rows.into_iter());
            return Ok(None);
        };
        if let Some(row) = rows.next() {
            self.number += 1;
            let line = encode_row(&self.format, row, self.number, &mut self.issues);
            self.output.push_str(&line);
            return Ok(None);
        }
        let mime = if self.format == "csv" { "text/csv;charset=utf-8" } else { "text/tab-separated-values;charset=utf-8" };
        let name = format!("{}.{}.{}", snapshot.id, self.table.name(), self.format);
        Ok(Some((TableFile { name, mime, bytes: std::mem::take(&mut self.output).into_bytes() }, std::mem::take(&mut self.issues))))
    }

    fn document(&self, snapshot: &FormsSnapshot) -> Result<(TableFile, Vec<TableIssue>), TableIssue> {
        let failed = |detail: String| TableIssue::new(format!("the export failed: {detail}"), format!("der Export ist fehlgeschlagen: {detail}"));
        let name = format!("{}.{}", snapshot.id, self.format);
        Ok(match self.format.as_str() {
            "xlsx" => {
                let (responses, mut issues) = response_table(snapshot);
                if snapshot.title.is_some() {
                    issues.push(TableIssue::new("the form title is not stored in a spreadsheet", "der Formulartitel wird nicht in der Tabellenkalkulation gespeichert"));
                }
                let workbook = build_text_xlsx(&[XlsxTextSheet { name: DEFINITION_SHEET.into(), rows: definition_rows(snapshot) }, XlsxTextSheet { name: RESPONSES_SHEET.into(), rows: responses }]);
                let bytes = semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&workbook).map_err(|error| failed(error.to_string()))?;
                (TableFile { name, mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", bytes }, issues)
            }
            "json" => {
                let bytes = semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&snapshot.to_value())).into_bytes();
                (TableFile { name, mime: "application/json", bytes }, Vec::new())
            }
            _ => {
                let bytes = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_document_archive(snapshot).map_err(|error| failed(error.to_string()))?;
                (TableFile { name, mime: "application/zip", bytes }, Vec::new())
            }
        })
    }
}

/// 📤️ Runs a [`TableExport`] to completion.
pub fn export_file(snapshot: &FormsSnapshot, format: &str, table: Option<&str>) -> Result<(TableFile, Vec<TableIssue>), TableIssue> {
    let mut export = TableExport::new(format, table)?;
    loop {
        if let Some(done) = export.advance(snapshot)? {
            return Ok(done);
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
