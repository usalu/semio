//! 📊️ Program tables: the named tables every tabular codec writes, the 7-column register sheet, and the import of both as document mutations that merge by id.
use crate::standards::v1::subsets::any::schema::kernel::{EntityHeader, EntityId, PluginError, TraceLink};
use crate::standards::v1::subsets::any::schema::mutations::{self as leaves, ProgramMutation};
use crate::standards::v1::subsets::any::schema::registers::catalog::{RegisterKey, RegisterRow};
use crate::standards::v1::subsets::any::schema::registers::{Adjacency, Governance, ProgramMeta, ProjectDefinition};
use crate::standards::v1::subsets::any::schema::snapshot::{ProgramBenchmarksChild, ProgramKnowledgeChild, ProgramSnapshot, ARCHITECT_PROGRAM_SCHEMA};
use semio_framework_diagnostic::Severity;
use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use semio_ui_locale::Locale;
use std::collections::HashSet;

/// 🏷️ The header of the register sheet.
pub const REGISTER_ROW_COLUMNS: [&str; 7] = ["register", "id", "name", "status", "priority", "tags", "source"];

const SINGLETON_TABLES: [&str; 3] = ["meta", "project", "governance"];
const EDGE_TABLES: [&str; 2] = ["adjacencies", "traces"];
const DERIVED_TABLE: &str = "program";
/// 📏️ The longest text one spreadsheet cell holds.
const CELL_CHARACTERS: usize = 32_767;
/// 🔢️ The largest integer a spreadsheet number cell holds exactly.
pub const EXACT_INTEGER: u64 = (1 << 53) - 1;

//#region 📤️Tables
/// 📊️ One named program table; a row is an object's own entries in field-declaration order.
pub struct ProgramExportTable {
    pub name: &'static str,
    pub rows: Vec<Vec<(String, DslValue)>>,
}

struct ProgramIdentity<'a> {
    schema: &'a str,
    knowledge: &'a ProgramKnowledgeChild,
    benchmarks: &'a ProgramBenchmarksChild,
}

impl ToValue for ProgramIdentity<'_> {
    fn to_value(&self) -> DslValue {
        DslValue::object([("schema".to_string(), self.schema.to_value()), ("knowledge".to_string(), self.knowledge.to_value()), ("benchmarks".to_string(), self.benchmarks.to_value())])
    }
}

impl ProgramExportTable {
    fn records<T: ToValue>(name: &'static str, records: &[T]) -> Result<Self, String> {
        let rows = records.iter().enumerate().map(|(index, record)| match record.to_value() {
            DslValue::Object(fields) => Ok(fields),
            _ => Err(format!("program export table {name} row {index} is not an object")),
        });
        Ok(Self { name, rows: rows.collect::<Result<_, _>>()? })
    }

    fn singleton<T: ToValue>(name: &'static str, value: &T) -> Result<Self, String> {
        Self::records(name, std::slice::from_ref(value))
    }
}

/// 🧭️ Every persisted program field as a stable named table.
pub fn program_export_tables(snapshot: &ProgramSnapshot) -> Result<Vec<ProgramExportTable>, String> {
    let mut tables = vec![
        ProgramExportTable::singleton(DERIVED_TABLE, &ProgramIdentity { schema: &snapshot.schema, knowledge: &snapshot.knowledge, benchmarks: &snapshot.benchmarks })?,
        ProgramExportTable::singleton("meta", &snapshot.meta)?,
        ProgramExportTable::singleton("project", &snapshot.project)?,
    ];
    macro_rules! registers {
        ($($field:ident),+ $(,)?) => {
            $(tables.push(ProgramExportTable::records(stringify!($field), &snapshot.$field)?);)+
        };
    }
    registers!(
        stakeholders, users, activities, functions, elements, quantities, relationships, adjacencies, processes, flows, access_rules, operations, equipment, resources, storage, environmental,
        human_factors, accessibility, privacy, safety, security, regulatory, site_context, organizational, services, infrastructure, information, communication, wayfinding, schedules, flexibility,
        growth, sustainability, resilience, costs, delivery, risks, conflicts, requirements, priorities, scenarios, options, decisions, validations, performance, quality, artifacts, assumptions,
        constraints, compliance_records, approvals, meetings, changes, collaboration, analyses, reports, search_filters, status_records, workshops, surveys, issues, audit_events, templates,
    );
    tables.push(ProgramExportTable::records("knowledge", &snapshot.knowledge_payload)?);
    tables.push(ProgramExportTable::records("benchmarks", &snapshot.benchmarks_payload)?);
    tables.push(ProgramExportTable::records("traces", &snapshot.traces)?);
    tables.push(ProgramExportTable::singleton("governance", &snapshot.governance)?);
    Ok(tables)
}

/// 🔤️ One field value as the text a spreadsheet cell shows for it.
pub fn cell_text(value: &DslValue) -> String {
    match value {
        DslValue::Null => String::new(),
        DslValue::Bool(flag) => flag.to_string(),
        DslValue::Number(Number::UInt(word)) if *word > EXACT_INTEGER => word.to_string(),
        DslValue::Number(_) => value.as_f64().map(|number| number.to_string()).unwrap_or_default(),
        DslValue::String(text) => text.clone(),
        DslValue::Bytes(_) | DslValue::Array(_) | DslValue::Object(_) => semio_framework_pack_json::to_json_string(value),
    }
}

fn member<'a>(entries: &'a [(String, DslValue)], key: &str) -> Option<&'a DslValue> {
    entries.iter().find(|(name, _)| name == key).map(|(_, value)| value)
}

fn text_member<'a>(entries: &'a [(String, DslValue)], key: &str) -> &'a str {
    member(entries, key).and_then(DslValue::as_str).unwrap_or_default()
}

fn set_member(entries: &mut Vec<(String, DslValue)>, key: &str, value: Option<DslValue>) {
    let position = entries.iter().position(|(name, _)| name == key);
    match (position, value) {
        (Some(position), Some(value)) => entries[position].1 = value,
        (Some(position), None) => {
            entries.remove(position);
        }
        (None, Some(value)) => entries.push((key.to_string(), value)),
        (None, None) => {}
    }
}

fn endpoints(table: &str) -> Option<(&'static str, &'static str)> {
    match table {
        "relationships" => Some(("sourceId", "targetId")),
        "adjacencies" => Some(("elementAId", "elementBId")),
        "traces" => Some(("fromId", "toId")),
        _ => None,
    }
}

fn register_row(table: &str, row: &[(String, DslValue)]) -> Vec<String> {
    let tags = member(row, "tags").and_then(DslValue::as_array).map(|tags| tags.iter().filter_map(DslValue::as_str).collect::<Vec<_>>().join(";")).unwrap_or_default();
    let source = match endpoints(table) {
        Some((left, right)) => format!("{}>{}", text_member(row, left), text_member(row, right)),
        None if table == "requirements" => text_member(row, "source").to_string(),
        None => String::new(),
    };
    let name = text_member(row, if table == "traces" { "kind" } else { "name" });
    vec![table.to_string(), text_member(row, "id").to_string(), name.to_string(), text_member(row, "status").to_string(), text_member(row, "priority").to_string(), tags, source]
}

fn is_register_table(name: &str) -> bool {
    name != DERIVED_TABLE && !SINGLETON_TABLES.contains(&name)
}

/// 📋️ The register sheet: the header, then one row per entity of every register and edge table, with what the sheet cannot carry.
pub fn register_grid(program: &ProgramSnapshot) -> Result<(Vec<Vec<String>>, Vec<TableDiagnostic>), PluginError> {
    let mut grid = vec![REGISTER_ROW_COLUMNS.iter().map(|column| column.to_string()).collect::<Vec<_>>()];
    let mut diagnostics = vec![TableDiagnostic::new(TableProblem::IdentityOnly, "", None, "")];
    for table in program_export_tables(program).map_err(PluginError::Csv)?.into_iter().filter(|table| is_register_table(table.name)) {
        for row in &table.rows {
            if member(row, "tags").and_then(DslValue::as_array).is_some_and(|tags| tags.iter().any(|tag| tag.as_str().is_some_and(|tag| tag.contains(';')))) {
                diagnostics.push(TableDiagnostic::new(TableProblem::Unrepresentable, table.name, Some(grid.len() + 1), "tags"));
            }
            grid.push(register_row(table.name, row));
        }
    }
    Ok((grid, diagnostics))
}

/// 📏️ The cells too long for a spreadsheet, per table and row.
pub fn oversized_cells(tables: &[ProgramExportTable]) -> Vec<TableDiagnostic> {
    tables
        .iter()
        .flat_map(|table| table.rows.iter().enumerate().flat_map(move |(index, row)| row.iter().filter(|(_, value)| cell_text(value).chars().count() > CELL_CHARACTERS).map(move |(column, _)| TableDiagnostic::new(TableProblem::Unrepresentable, table.name, Some(index + 2), column))))
        .collect()
}
//#endregion 📤️Tables

//#region ⚠️Diagnostics
/// ⚠️ Why a table, column or row could not be carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableProblem {
    UnknownColumn,
    UnknownSheet,
    UnknownRegister,
    MissingId,
    DuplicateId,
    BadValue,
    MissingEndpoints,
    ColumnIgnored,
    Rejected,
    Unrepresentable,
    IdentityOnly,
}

/// 🩺️ One reported problem: where it is (spreadsheet row, header is row 1) and what it concerns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableDiagnostic {
    pub problem: TableProblem,
    pub table: String,
    pub row: Option<usize>,
    pub detail: String,
}

impl TableDiagnostic {
    fn new(problem: TableProblem, table: &str, row: Option<usize>, detail: &str) -> Self {
        Self { problem, table: table.to_string(), row, detail: detail.to_string() }
    }

    /// 🗣️ The sentence shown to the user.
    pub fn message(&self, locale: Locale) -> String {
        let (en, de) = match self.problem {
            TableProblem::UnknownColumn => ("unknown column was not imported", "unbekannte Spalte wurde nicht importiert"),
            TableProblem::UnknownSheet => ("unknown table was not imported", "unbekannte Tabelle wurde nicht importiert"),
            TableProblem::UnknownRegister => ("row skipped, unknown register", "Zeile übersprungen, unbekanntes Register"),
            TableProblem::MissingId => ("row skipped, the id is missing", "Zeile übersprungen, die Kennung fehlt"),
            TableProblem::DuplicateId => ("row skipped, the id appeared before", "Zeile übersprungen, die Kennung kam bereits vor"),
            TableProblem::BadValue => ("row skipped, unreadable value", "Zeile übersprungen, unlesbarer Wert"),
            TableProblem::MissingEndpoints => ("row skipped, both endpoints are needed as from>to", "Zeile übersprungen, beide Endpunkte werden als von>nach benötigt"),
            TableProblem::ColumnIgnored => ("value ignored, this register has no such field", "Wert ignoriert, dieses Register hat kein solches Feld"),
            TableProblem::Rejected => ("row refused", "Zeile abgelehnt"),
            TableProblem::Unrepresentable => ("the file format cannot hold this value", "das Dateiformat kann diesen Wert nicht aufnehmen"),
            TableProblem::IdentityOnly => ("the register sheet carries identity columns only, use xlsx or json for all fields", "die Registertabelle enthält nur Stammspalten, für alle Felder xlsx oder json verwenden"),
        };
        let row_word = match locale {
            Locale::En => "row",
            Locale::De => "Zeile",
        };
        let place = [(!self.table.is_empty()).then(|| self.table.clone()), self.row.map(|row| format!("{row_word} {row}"))].into_iter().flatten().collect::<Vec<_>>().join(", ");
        let text = match locale {
            Locale::En => en,
            Locale::De => de,
        };
        let detail = if self.detail.is_empty() { String::new() } else { format!(" ({})", self.detail) };
        if place.is_empty() {
            format!("{text}{detail}")
        } else {
            format!("{place}: {text}{detail}")
        }
    }
}
//#endregion ⚠️Diagnostics

//#region 🧬️Schema
static SCHEMA: std::sync::LazyLock<DslValue> = std::sync::LazyLock::new(|| semio_framework_pack_json::from_json_str(include_str!("../../🧬️schema/📸️snapshot/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed program schema is JSON"));

fn entries(value: &DslValue) -> &[(String, DslValue)] {
    match value {
        DslValue::Object(entries) => entries,
        _ => &[],
    }
}

fn path<'a>(value: &'a DslValue, keys: &[&str]) -> Option<&'a DslValue> {
    keys.iter().try_fold(value, |value, key| member(entries(value), key))
}

fn definition(name: &str) -> &'static DslValue {
    path(&SCHEMA, &["$defs", name]).expect("the schema defines every row type")
}

fn row_definition(table: &str) -> Option<&'static DslValue> {
    let name = match table {
        "adjacencies" => "Adjacency",
        "traces" => "TraceLink",
        "meta" => "ProgramMeta",
        "project" => "ProjectDefinition",
        "governance" => "Governance",
        table => {
            let collections = path(&SCHEMA, &["x-semio-collection-catalog", "collections"])?.as_array()?;
            collections.iter().find(|collection| text_member(entries(collection), "diffField") == table).map(|collection| text_member(entries(collection), "row"))?
        }
    };
    Some(definition(name))
}

#[derive(Clone, Copy, PartialEq)]
enum CellType {
    Text,
    Integer,
    Number,
    Boolean,
    Json,
}

fn resolve(schema: &'static DslValue) -> (CellType, bool, &'static DslValue) {
    let fields = entries(schema);
    if let Some(reference) = member(fields, "$ref").and_then(DslValue::as_str) {
        return match reference.rsplit('/').next().unwrap_or_default() {
            "Binary64Transport" => (CellType::Number, false, schema),
            "Unsigned64Transport" => (CellType::Integer, false, schema),
            name => resolve(definition(name)),
        };
    }
    if let Some(options) = member(fields, "anyOf").and_then(DslValue::as_array) {
        let is_null = |option: &DslValue| text_member(entries(option), "type") == "null";
        let nullable = options.iter().any(is_null);
        return match options.iter().find(|option| !is_null(option)) {
            Some(option) => {
                let (kind, inner, schema) = resolve(option);
                (kind, nullable || inner, schema)
            }
            None => (CellType::Json, true, schema),
        };
    }
    let kind = match text_member(fields, "type") {
        "string" => CellType::Text,
        "integer" => CellType::Integer,
        "number" => CellType::Number,
        "boolean" => CellType::Boolean,
        _ => CellType::Json,
    };
    (kind, false, schema)
}

fn default_value(schema: &'static DslValue) -> DslValue {
    let (kind, nullable, schema) = resolve(schema);
    if nullable {
        return DslValue::Null;
    }
    let fields = entries(schema);
    match kind {
        CellType::Text => member(fields, "enum").and_then(DslValue::as_array).and_then(|values| values.first()).cloned().unwrap_or_else(|| DslValue::String(String::new())),
        CellType::Integer => DslValue::uint(0),
        CellType::Number => DslValue::float(0.0),
        CellType::Boolean => DslValue::Bool(false),
        CellType::Json if text_member(fields, "type") == "array" => DslValue::Array(Vec::new()),
        CellType::Json => default_object(schema),
    }
}

fn default_object(schema: &'static DslValue) -> DslValue {
    let properties = path(schema, &["properties"]).map(entries).unwrap_or_default();
    let required = path(schema, &["required"]).and_then(DslValue::as_array).unwrap_or_default();
    DslValue::Object(required.iter().filter_map(DslValue::as_str).filter_map(|name| Some((name.to_string(), default_value(member(properties, name)?)))).collect())
}

fn enum_value(name: &str, text: &str) -> Option<DslValue> {
    path(definition(name), &["enum"])?.as_array()?.iter().find(|value| value.as_str().is_some_and(|value| value.eq_ignore_ascii_case(text))).cloned()
}

fn read_cell(schema: &'static DslValue, required: bool, text: &str) -> Result<Option<DslValue>, ()> {
    let (kind, nullable, _) = resolve(schema);
    if text.is_empty() {
        return Ok(if nullable { Some(DslValue::Null) } else { required.then(|| default_value(schema)) });
    }
    let value = match kind {
        CellType::Text => DslValue::String(text.to_string()),
        CellType::Integer => DslValue::uint(text.parse::<u64>().map_err(|_| ())?),
        CellType::Number => DslValue::float(text.parse::<f64>().ok().filter(|number| number.is_finite()).ok_or(())?),
        CellType::Boolean => DslValue::Bool(match text.to_ascii_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => return Err(()),
        }),
        CellType::Json => semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| ())?,
    };
    Ok(Some(value))
}
//#endregion 🧬️Schema

//#region 📥️Import
/// 📥️ One import: the mutations that perform it, the program they produce through the central applier, and what was reported.
#[derive(Clone, Debug, PartialEq)]
pub struct TableImport {
    pub snapshot: ProgramSnapshot,
    pub mutations: Vec<ProgramMutation>,
    pub diagnostics: Vec<TableDiagnostic>,
}

/// 📄️ One sheet as display text; `rows[0]` is the header in spreadsheet row 1.
pub struct TextTable {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

/// 🧾️ One record of a named table in native field values, with the row or entry it came from.
pub struct TableRecord {
    pub table: String,
    pub row: usize,
    pub value: DslValue,
}

struct ImportRun {
    work: ProgramSnapshot,
    mutations: Vec<ProgramMutation>,
    diagnostics: Vec<TableDiagnostic>,
    seen: HashSet<(String, String)>,
}

impl ImportRun {
    fn new(program: &ProgramSnapshot) -> Self {
        Self { work: program.clone(), mutations: Vec::new(), diagnostics: Vec::new(), seen: HashSet::new() }
    }

    fn report(&mut self, problem: TableProblem, table: &str, row: Option<usize>, detail: &str) {
        self.diagnostics.push(TableDiagnostic::new(problem, table, row, detail));
    }

    fn finish(self) -> TableImport {
        TableImport { snapshot: self.work, mutations: self.mutations, diagnostics: self.diagnostics }
    }

    fn emit(&mut self, mutation: ProgramMutation, table: &str, row: usize) -> bool {
        use protocol::{ColdMutation, Mutation};
        let (diff, messages) = mutation.diff(&self.work).into_parts();
        if let Some(message) = messages.iter().find(|message| matches!(message.level, Severity::Error | Severity::Fatal)) {
            self.report(TableProblem::Rejected, table, Some(row), &message.message);
            return false;
        }
        match protocol::apply_diff_cold(&diff, &self.work) {
            Ok(next) => {
                self.work = next;
                self.mutations.push(mutation);
                true
            }
            Err(error) => {
                self.report(TableProblem::Rejected, table, Some(row), &error.message);
                false
            }
        }
    }

    /// 🔎️ The record the program already holds under this table and id.
    fn existing(&self, table: &str, id: &str) -> Option<DslValue> {
        let id = EntityId(id.to_string());
        match table {
            "meta" => Some(self.work.meta.to_value()),
            "project" => Some(self.work.project.to_value()),
            "governance" => Some(self.work.governance.to_value()),
            "adjacencies" => self.work.adjacencies.iter().find(|row| row.header.id == id).map(ToValue::to_value),
            "traces" => self.work.traces.iter().find(|row| row.id == id).map(ToValue::to_value),
            table => {
                let key = RegisterKey::from_diff_field(table)?;
                let tagged = key.row_at(&self.work, key.position(&self.work, &id)?)?.to_value();
                member(entries(&tagged), "row").cloned()
            }
        }
    }

    fn record(&mut self, table: &str, row: usize, value: DslValue) {
        let outcome = match table {
            "meta" => ProgramMeta::from_value(value).map(|next| {
                if next != self.work.meta {
                    self.emit(ProgramMutation::ReplaceMeta(leaves::replace_meta::ReplaceMeta { new_meta: next }), table, row);
                }
            }),
            "project" => ProjectDefinition::from_value(value).map(|next| {
                if next != self.work.project {
                    self.emit(ProgramMutation::ReplaceProject(leaves::replace_project::ReplaceProject { new_project: next }), table, row);
                }
            }),
            "governance" => Governance::from_value(value).map(|next| {
                if next != self.work.governance {
                    self.emit(ProgramMutation::ReplaceGovernance(leaves::replace_governance::ReplaceGovernance { new_governance: next }), table, row);
                }
            }),
            "adjacencies" => Adjacency::from_value(value).map(|next| self.adjacency(next, row)),
            "traces" => TraceLink::from_value(value).map(|next| {
                if !self.work.traces.contains(&next) {
                    self.emit(ProgramMutation::ConnectTrace(leaves::connect_trace::ConnectTrace { trace: next, index: None }), table, row);
                }
            }),
            table => {
                let Some(key) = RegisterKey::from_diff_field(table) else { return self.report(TableProblem::UnknownSheet, table, None, "") };
                RegisterRow::from_value(DslValue::object([("register".to_string(), key.to_value()), ("row".to_string(), value)])).map(|next| self.register(key, next, table, row))
            }
        };
        if let Err(error) = outcome {
            self.report(TableProblem::BadValue, table, Some(row), &error.to_string());
        }
    }

    fn register(&mut self, key: RegisterKey, next: RegisterRow, table: &str, row: usize) {
        let id = next.header().id.clone();
        let Some(existing) = key.position(&self.work, &id).and_then(|position| key.row_at(&self.work, position)) else {
            self.emit(ProgramMutation::CreateRegisterRow(leaves::create_register_row::CreateRegisterRow { row: next, index: None }), table, row);
            return;
        };
        if existing == next {
            return;
        }
        let new_name = next.header().name.clone();
        let mut tagged = entries(&existing.to_value()).to_vec();
        let mut record = member(&tagged, "row").map(entries).unwrap_or_default().to_vec();
        set_member(&mut record, "name", Some(DslValue::String(new_name.clone())));
        set_member(&mut tagged, "row", Some(DslValue::Object(record)));
        let renamed = RegisterRow::from_value(DslValue::Object(tagged)).is_ok_and(|candidate| candidate == next);
        let mutation = if renamed {
            ProgramMutation::RenameRegisterRow(leaves::rename_register_row::RenameRegisterRow { register: key, id, new_name })
        } else {
            ProgramMutation::ReplaceRegisterRow(leaves::replace_register_row::ReplaceRegisterRow { row: next })
        };
        self.emit(mutation, table, row);
    }

    fn adjacency(&mut self, next: Adjacency, row: usize) {
        if self.work.adjacencies.contains(&next) {
            return;
        }
        let moved = self.work.adjacencies.iter().any(|edge| edge.header.id == next.header.id && (&edge.element_a_id, &edge.element_b_id) != (&next.element_a_id, &next.element_b_id));
        if moved && !self.emit(ProgramMutation::DisconnectAdjacency(leaves::disconnect_adjacency::DisconnectAdjacency { id: next.header.id.clone() }), "adjacencies", row) {
            return;
        }
        self.emit(ProgramMutation::ConnectAdjacency(leaves::connect_adjacency::ConnectAdjacency { adjacency: next, index: None }), "adjacencies", row);
    }

    fn sheet_row(&mut self, columns: &[Option<usize>; 7], cells: &[String], row: usize) {
        let cell = |column: usize| columns[column].map(|index| cells.get(index).map(String::as_str).unwrap_or_default());
        let table = cell(0).unwrap_or_default().trim();
        let id = cell(1).unwrap_or_default().trim();
        let Some(schema) = row_definition(table).filter(|_| is_register_table(table)) else { return self.report(TableProblem::UnknownRegister, "", Some(row), table) };
        if id.is_empty() {
            return self.report(TableProblem::MissingId, table, Some(row), "");
        }
        if !self.seen.insert((table.to_string(), id.to_string())) {
            return self.report(TableProblem::DuplicateId, table, Some(row), id);
        }
        let existing = self.existing(table, id);
        let new = existing.is_none();
        let mut record = entries(&existing.unwrap_or_else(|| {
            let mut record = entries(&default_object(schema)).to_vec();
            if table != "traces" {
                for (name, value) in entries(&EntityHeader::new(EntityId(id.to_string()), "").to_value()) {
                    set_member(&mut record, name, Some(value.clone()));
                }
            }
            set_member(&mut record, "id", Some(DslValue::String(id.to_string())));
            DslValue::Object(record)
        }))
        .to_vec();
        if let Some(name) = cell(2) {
            if table != "traces" {
                set_member(&mut record, "name", Some(DslValue::String(name.to_string())));
            } else if !name.is_empty() {
                let Some(kind) = enum_value("TraceKind", name.trim()) else { return self.report(TableProblem::BadValue, table, Some(row), name) };
                set_member(&mut record, "kind", Some(kind));
            }
        }
        for (column, field, values) in [(3, "status", "LifecycleStatus"), (4, "priority", "Priority")] {
            let Some(text) = cell(column).map(str::trim).filter(|text| !text.is_empty()) else { continue };
            if table == "traces" {
                self.report(TableProblem::ColumnIgnored, table, Some(row), field);
                continue;
            }
            let Some(value) = enum_value(values, text) else { return self.report(TableProblem::BadValue, table, Some(row), text) };
            set_member(&mut record, field, Some(value));
        }
        if let Some(tags) = cell(5) {
            if table != "traces" {
                let tags: Vec<DslValue> = tags.split(';').filter(|tag| !tag.is_empty()).map(|tag| DslValue::String(tag.to_string())).collect();
                set_member(&mut record, "tags", (!tags.is_empty()).then(|| DslValue::Array(tags)));
            }
        }
        let source = cell(6);
        if let Some((left, right)) = endpoints(table) {
            match source.and_then(|source| source.split_once('>')).map(|(a, b)| (a.trim(), b.trim())).filter(|(a, b)| !a.is_empty() && !b.is_empty()) {
                Some((a, b)) => {
                    set_member(&mut record, left, Some(DslValue::String(a.to_string())));
                    set_member(&mut record, right, Some(DslValue::String(b.to_string())));
                }
                None if new || source.is_some_and(|source| !source.is_empty()) => return self.report(TableProblem::MissingEndpoints, table, Some(row), source.unwrap_or_default()),
                None => {}
            }
        } else if table == "requirements" {
            if let Some(source) = source {
                if !source.is_empty() {
                    set_member(&mut record, "source", Some(DslValue::String(source.to_string())));
                } else if member(&record, "source").is_some_and(|value| value.as_str().is_some_and(|value| !value.is_empty())) {
                    set_member(&mut record, "source", Some(DslValue::Null));
                }
            }
        } else if source.is_some_and(|source| !source.is_empty()) {
            self.report(TableProblem::ColumnIgnored, table, Some(row), "source");
        }
        self.record(table, row, DslValue::Object(record));
    }

    fn register_sheet(&mut self, rows: &[Vec<String>]) -> Result<(), PluginError> {
        let header = rows.first().ok_or_else(|| PluginError::Csv("the file is empty".into()))?;
        let mut columns = [None; 7];
        for (index, name) in header.iter().enumerate() {
            let name = name.trim_start_matches('\u{feff}').trim();
            match REGISTER_ROW_COLUMNS.iter().position(|column| column.eq_ignore_ascii_case(name)) {
                Some(column) if columns[column].is_none() => columns[column] = Some(index),
                _ if !name.is_empty() => self.report(TableProblem::UnknownColumn, "", Some(1), name),
                _ => {}
            }
        }
        if columns[0].is_none() || columns[1].is_none() {
            return Err(PluginError::Csv(format!("the header needs the columns register and id, got: {}", header.join(", "))));
        }
        let mut data: Vec<(usize, &Vec<String>)> = rows.iter().enumerate().skip(1).filter(|(_, cells)| cells.iter().any(|cell| !cell.trim().is_empty())).map(|(index, cells)| (index + 1, cells)).collect();
        data.sort_by_key(|(_, cells)| columns[0].and_then(|index| cells.get(index)).is_some_and(|table| EDGE_TABLES.contains(&table.trim())));
        for (row, cells) in data {
            self.sheet_row(&columns, cells, row);
        }
        Ok(())
    }

    fn typed_sheet(&mut self, sheet: &TextTable) {
        let table = sheet.name.as_str();
        let Some((header, data)) = sheet.rows.split_first() else { return };
        let Some(schema) = row_definition(table) else {
            if table != DERIVED_TABLE {
                self.report(TableProblem::UnknownSheet, table, None, "");
            }
            return;
        };
        let properties = path(schema, &["properties"]).map(entries).unwrap_or_default();
        let required = path(schema, &["required"]).and_then(DslValue::as_array).unwrap_or_default();
        for name in header.iter().filter(|name| !name.is_empty() && member(properties, name).is_none()) {
            self.report(TableProblem::UnknownColumn, table, Some(1), name);
        }
        let singleton = SINGLETON_TABLES.contains(&table);
        let id_column = header.iter().position(|name| name == "id");
        'rows: for (index, cells) in data.iter().enumerate().filter(|(_, cells)| cells.iter().any(|cell| !cell.is_empty())) {
            let row = index + 2;
            let id = id_column.and_then(|column| cells.get(column)).map(String::as_str).unwrap_or_default();
            if !singleton {
                if id.is_empty() {
                    self.report(TableProblem::MissingId, table, Some(row), "");
                    continue;
                }
                if !self.seen.insert((table.to_string(), id.to_string())) {
                    self.report(TableProblem::DuplicateId, table, Some(row), id);
                    continue;
                }
            }
            let existing = self.existing(table, id);
            let new = existing.is_none();
            let mut record = entries(&existing.unwrap_or_else(|| default_object(schema))).to_vec();
            for (column, name) in header.iter().enumerate() {
                let Some(property) = member(properties, name) else { continue };
                let text = cells.get(column).map(String::as_str).unwrap_or_default();
                if !new && text == member(&record, name).map(cell_text).unwrap_or_default() {
                    continue;
                }
                match read_cell(property, required.iter().any(|field| field.as_str() == Some(name)), text) {
                    Ok(value) => set_member(&mut record, name, value),
                    Err(()) => {
                        self.report(TableProblem::BadValue, table, Some(row), name);
                        continue 'rows;
                    }
                }
            }
            self.record(table, row, DslValue::Object(record));
        }
    }
}

/// 📋️ Imports one register sheet (header mapped by name) into `program`.
pub fn import_register_grid(program: &ProgramSnapshot, rows: &[Vec<String>]) -> Result<TableImport, PluginError> {
    let mut run = ImportRun::new(program);
    run.register_sheet(rows)?;
    Ok(run.finish())
}

/// 📚️ Imports a workbook: a single register sheet, or one sheet per program table with every field.
pub fn import_sheets(program: &ProgramSnapshot, sheets: &[TextTable]) -> Result<TableImport, PluginError> {
    let register_sheet = |sheet: &TextTable| sheet.rows.first().is_some_and(|header| header.iter().any(|name| name.trim().eq_ignore_ascii_case("register")) && header.iter().any(|name| name.trim().eq_ignore_ascii_case("id")));
    if let [sheet] = sheets {
        if register_sheet(sheet) {
            return import_register_grid(program, &sheet.rows);
        }
    }
    if !sheets.iter().any(|sheet| row_definition(&sheet.name).is_some()) {
        return Err(PluginError::Csv("no sheet is a register sheet or a program table".into()));
    }
    let mut run = ImportRun::new(program);
    let mut ordered: Vec<&TextTable> = sheets.iter().collect();
    ordered.sort_by_key(|sheet| EDGE_TABLES.contains(&sheet.name.as_str()));
    for sheet in ordered {
        run.typed_sheet(sheet);
    }
    Ok(run.finish())
}

/// 🧾️ Imports records that already carry native field values.
pub fn import_records(program: &ProgramSnapshot, mut records: Vec<TableRecord>) -> TableImport {
    let mut run = ImportRun::new(program);
    records.sort_by_key(|record| EDGE_TABLES.contains(&record.table.as_str()));
    for record in records.into_iter().filter(|record| record.table != DERIVED_TABLE) {
        let id = text_member(entries(&record.value), "id").to_string();
        if !SINGLETON_TABLES.contains(&record.table.as_str()) && !id.is_empty() && !run.seen.insert((record.table.clone(), id.clone())) {
            run.report(TableProblem::DuplicateId, &record.table, Some(record.row), &id);
            continue;
        }
        run.record(&record.table, record.row, record.value);
    }
    run.finish()
}

/// 📸️ Imports another program (a parsed document) record by record.
pub fn import_snapshot(program: &ProgramSnapshot, source: &ProgramSnapshot) -> Result<TableImport, PluginError> {
    let records = program_export_tables(source)
        .map_err(PluginError::Csv)?
        .into_iter()
        .flat_map(|table| table.rows.into_iter().enumerate().map(move |(index, row)| TableRecord { table: table.name.to_string(), row: index + 1, value: DslValue::Object(row) }))
        .collect();
    Ok(import_records(program, records))
}

/// 🔣️ Imports the program JSON projection: every top-level table it carries, entry by entry.
pub fn import_json_value(program: &ProgramSnapshot, document: DslValue) -> Result<TableImport, PluginError> {
    use semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::io::program_json::convert;
    let DslValue::Object(fields) = document else { return Err(PluginError::Csv("the JSON document is not an object".into())) };
    if member(&fields, "schema").and_then(DslValue::as_str).is_some_and(|schema| !schema.is_empty() && schema != ARCHITECT_PROGRAM_SCHEMA) {
        return Err(PluginError::Csv(format!("the JSON document is not an {ARCHITECT_PROGRAM_SCHEMA}")));
    }
    let template = convert(ProgramSnapshot::default().to_value(), false).map_err(PluginError::Csv)?;
    let tables = program_export_tables(program).map_err(PluginError::Csv)?;
    let camel = |name: &str| {
        let mut words = name.split('_');
        let head = words.next().unwrap_or_default().to_string();
        words.fold(head, |out, word| out + &word[..1].to_ascii_uppercase() + &word[1..])
    };
    let mut records = Vec::new();
    let mut unreadable = Vec::new();
    let mut known = vec!["schema".to_string(), "knowledge".to_string(), "benchmarks".to_string()];
    for table in tables.iter().filter(|table| table.name != DERIVED_TABLE) {
        let key = match table.name {
            "knowledge" => "knowledgePayload".to_string(),
            "benchmarks" => "benchmarksPayload".to_string(),
            name => camel(name),
        };
        known.push(key.clone());
        let Some(value) = member(&fields, &key) else { continue };
        let singleton = SINGLETON_TABLES.contains(&table.name);
        let values = if singleton { std::slice::from_ref(value) } else { value.as_array().unwrap_or_default() };
        for (index, value) in values.iter().enumerate() {
            let mut wire = entries(&template).to_vec();
            set_member(&mut wire, &key, Some(if singleton { value.clone() } else { DslValue::Array(vec![value.clone()]) }));
            match convert(DslValue::Object(wire), true) {
                Ok(native) => {
                    let native = member(entries(&native), &key).cloned().unwrap_or(DslValue::Null);
                    let native = if singleton { native } else { native.as_array().and_then(|rows| rows.first()).cloned().unwrap_or(DslValue::Null) };
                    records.push(TableRecord { table: table.name.to_string(), row: index + 1, value: native });
                }
                Err(message) => unreadable.push(TableDiagnostic::new(TableProblem::BadValue, table.name, Some(index + 1), &message)),
            }
        }
    }
    let mut import = import_records(program, records);
    unreadable.extend(fields.iter().filter(|(name, _)| !known.contains(name)).map(|(name, _)| TableDiagnostic::new(TableProblem::UnknownSheet, name, None, "")));
    import.diagnostics.splice(0..0, unreadable);
    Ok(import)
}
//#endregion 📥️Import
