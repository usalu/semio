//! 🔀️ Sequence files in and out: the step table csv, tsv and xlsx share, the whole-file codecs of every format and the losses they report.

use crate::{SequenceEdge, SequenceHostSnapshot, SequenceSnapshot, SequenceStep, SlotRef, StepParams, SEQUENCE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};
use semio_s_artifact_stdio_csv::{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_md::schema::snapshot::MdBlock;
use semio_s_artifact_stdio_tsv::{TsvSnapshot, STDIO_TSV_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxSnapshot, XlsxWorkbook};

/// 📋️ The columns of the step table, one row per step; `edges` lists the flow edges leaving the step.
pub const COLUMNS: [&str; 9] = ["id", "kind", "params", "x", "y", "slotOwner", "slotName", "collapsed", "edges"];
const SHEET: &str = "sequence";

/// 🗂️ A file format the sequence editor reads and writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Csv,
    Tsv,
    Xlsx,
    Md,
    Json,
    Txt,
}

impl Format {
    pub const ALL: [Format; 6] = [Format::Csv, Format::Tsv, Format::Xlsx, Format::Md, Format::Json, Format::Txt];

    pub fn extension(self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Tsv => "tsv",
            Format::Xlsx => "xlsx",
            Format::Md => "md",
            Format::Json => "json",
            Format::Txt => "txt",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Format::Csv => "text/csv",
            Format::Tsv => "text/tab-separated-values",
            Format::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Format::Md => "text/markdown",
            Format::Json => "application/json",
            Format::Txt => "text/plain",
        }
    }

    /// 🏷️ The English and German choice label.
    pub fn labels(self) -> (&'static str, &'static str) {
        match self {
            Format::Csv => ("CSV table (.csv)", "CSV-Tabelle (.csv)"),
            Format::Tsv => ("TSV table (.tsv)", "TSV-Tabelle (.tsv)"),
            Format::Xlsx => ("Excel workbook (.xlsx)", "Excel-Arbeitsmappe (.xlsx)"),
            Format::Md => ("Markdown (.md)", "Markdown (.md)"),
            Format::Json => ("JSON (.json)", "JSON (.json)"),
            Format::Txt => ("Sequence text (.txt)", "Sequenztext (.txt)"),
        }
    }

    pub fn from_extension(extension: &str) -> Option<Format> {
        Format::ALL.into_iter().find(|format| format.extension().eq_ignore_ascii_case(extension.trim_start_matches('.')))
    }
}

/// 📉️ Something a conversion could not carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    pub code: &'static str,
    pub place: String,
}

impl Loss {
    fn new(code: &'static str, place: impl Into<String>) -> Self {
        Self { code, place: place.into() }
    }

    /// 💬️ The message shown to the user, in German when `de`.
    pub fn message(&self, de: bool) -> String {
        let (en, german) = match self.code {
            "sequence.exchange.separator" => ("a tab or line break was replaced by a space", "ein Tabulator oder Zeilenumbruch wurde durch ein Leerzeichen ersetzt"),
            "sequence.exchange.control-character" => ("a control character was replaced by a space", "ein Steuerzeichen wurde durch ein Leerzeichen ersetzt"),
            "sequence.exchange.edge-without-source" => ("a flow edge without a source step was dropped", "eine Flusskante ohne Ausgangsschritt wurde verworfen"),
            "sequence.exchange.edge-without-target" => ("a flow edge to a missing step was dropped", "eine Flusskante zu einem fehlenden Schritt wurde verworfen"),
            "sequence.exchange.unknown-column" => ("an unknown column was ignored", "eine unbekannte Spalte wurde ignoriert"),
            "sequence.exchange.extra-sheet" => ("an additional worksheet was ignored", "ein weiteres Arbeitsblatt wurde ignoriert"),
            "sequence.exchange.formula" => ("a formula was replaced by its stored value", "eine Formel wurde durch ihren gespeicherten Wert ersetzt"),
            "sequence.exchange.missing-kind" => ("a step without a kind became computation.import", "ein Schritt ohne Art wurde zu computation.import"),
            _ => ("something was lost", "etwas ging verloren"),
        };
        format!("{}: {}", self.place, if de { german } else { en })
    }
}

/// 🩺️ The losses as io warnings.
pub fn diagnostics(losses: &[Loss]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    losses.iter().map(|loss| semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new(loss.code), severity: semio_framework_diagnostic::Severity::Warning, span: semio_framework_diagnostic::TextSpan::at(1, 1), message: loss.message(false), expected: None, scope: Default::default() }).collect()
}

/// 🧯️ Why a file cannot be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExchangeError(pub String);

impl std::fmt::Display for ExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ExchangeError {}

fn fail(detail: impl std::fmt::Display) -> ExchangeError {
    ExchangeError(detail.to_string())
}

/// 🔢️ One typed cell of the step table.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Bool(bool),
}

impl Cell {
    pub fn text(&self) -> String {
        match self {
            Cell::Text(text) => text.clone(),
            Cell::Number(number) => number.to_string(),
            Cell::Bool(flag) => flag.to_string(),
        }
    }
}

#[derive(semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
struct EdgeCell {
    id: String,
    to: String,
}

/// 📤️ The header row and one row per step.
pub fn table_of(host: &SequenceHostSnapshot) -> (Vec<Vec<Cell>>, Vec<Loss>) {
    let mut rows = vec![COLUMNS.iter().map(|name| Cell::Text((*name).into())).collect::<Vec<_>>()];
    for step in &host.steps {
        let edges: Vec<EdgeCell> = host.edges.iter().filter(|edge| edge.from == step.id).map(|edge| EdgeCell { id: edge.id.clone(), to: edge.to.clone() }).collect();
        rows.push(vec![
            Cell::Text(step.id.clone()),
            Cell::Text(step.kind.clone()),
            Cell::Text(semio_framework_pack_json::to_json_string(&step.params.0)),
            Cell::Number(step.x),
            Cell::Number(step.y),
            Cell::Text(step.slot.as_ref().map(|slot| slot.owner.clone()).unwrap_or_default()),
            Cell::Text(step.slot.as_ref().map(|slot| slot.name.clone()).unwrap_or_default()),
            Cell::Bool(step.collapsed),
            Cell::Text(if edges.is_empty() { String::new() } else { semio_framework_pack_json::to_json_string(&edges) }),
        ]);
    }
    let losses = host.edges.iter().filter(|edge| !host.steps.iter().any(|step| step.id == edge.from)).map(|edge| Loss::new("sequence.exchange.edge-without-source", edge.id.clone())).collect();
    (rows, losses)
}

/// 📥️ The snapshot a header row and step rows describe; columns are found by name.
pub fn host_of_table(rows: &[Vec<Cell>]) -> Result<(SequenceHostSnapshot, Vec<Loss>), ExchangeError> {
    let header: Vec<String> = rows.first().ok_or_else(|| fail("the table has no header row"))?.iter().map(|cell| cell.text().trim().to_string()).collect();
    let mut losses: Vec<Loss> = header.iter().filter(|name| !name.is_empty() && !COLUMNS.contains(&name.as_str())).map(|name| Loss::new("sequence.exchange.unknown-column", name.clone())).collect();
    let column = |name: &str| header.iter().position(|found| found == name);
    let id_column = column("id").ok_or_else(|| fail("the table has no id column"))?;
    let mut steps: Vec<SequenceStep> = Vec::new();
    let mut edges: Vec<SequenceEdge> = Vec::new();
    for (index, row) in rows.iter().enumerate().skip(1) {
        if row.iter().all(|cell| cell.text().is_empty()) {
            continue;
        }
        let place = format!("row {}", index + 1);
        let text = |name: &str| column(name).and_then(|at| row.get(at)).map(Cell::text).unwrap_or_default();
        let number = |name: &str, fallback: f64| -> Result<f64, ExchangeError> {
            let value = text(name);
            if value.trim().is_empty() {
                return Ok(fallback);
            }
            value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| fail(format!("{place}: {name} is not a number: {value}")))
        };
        let id = row.get(id_column).map(Cell::text).unwrap_or_default();
        if id.is_empty() {
            return Err(fail(format!("{place}: the step id is empty")));
        }
        if steps.iter().any(|step| step.id == id) {
            return Err(fail(format!("{place}: the step id {id} occurs twice")));
        }
        let mut kind = text("kind");
        if kind.is_empty() {
            losses.push(Loss::new("sequence.exchange.missing-kind", place.clone()));
            kind = "computation.import".into();
        }
        let params = match text("params") {
            params if params.trim().is_empty() => StepParams::new(),
            params => semio_framework_pack_json::from_json_str(&params, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| fail(format!("{place}: params: {error}")))?,
        };
        let outgoing = text("edges");
        if !outgoing.trim().is_empty() {
            let cells: Vec<EdgeCell> = semio_framework_pack_json::from_json_str(&outgoing, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| fail(format!("{place}: edges: {error}")))?;
            edges.extend(cells.into_iter().map(|cell| SequenceEdge { id: cell.id, from: id.clone(), to: cell.to }));
        }
        let owner = text("slotOwner");
        let collapsed = match text("collapsed").trim().to_ascii_lowercase().as_str() {
            "" | "false" | "0" => false,
            "true" | "1" => true,
            other => return Err(fail(format!("{place}: collapsed is neither true nor false: {other}"))),
        };
        let x = number("x", steps.len() as f64 * 280.0)?;
        let y = number("y", 0.0)?;
        let slot = (!owner.is_empty()).then(|| SlotRef { owner, name: text("slotName") });
        steps.push(SequenceStep { id, kind, params, x, y, slot, collapsed });
    }
    edges.retain(|edge| {
        let found = steps.iter().any(|step| step.id == edge.to);
        if !found {
            losses.push(Loss::new("sequence.exchange.edge-without-target", edge.id.clone()));
        }
        found
    });
    Ok((SequenceHostSnapshot { schema: SEQUENCE_DOCUMENT_SCHEMA.into(), steps, edges }, losses))
}

/// 🧼️ Replaces the characters a format cannot hold and reports each cell touched.
fn clean(rows: &mut [Vec<Cell>], forbidden: fn(char) -> bool, code: &'static str, losses: &mut Vec<Loss>) {
    for (index, row) in rows.iter_mut().enumerate() {
        for (column, cell) in row.iter_mut().enumerate() {
            if let Cell::Text(text) = cell {
                if text.contains(forbidden) {
                    *text = text.replace(forbidden, " ");
                    losses.push(Loss::new(code, format!("row {} {}", index + 1, COLUMNS.get(column).copied().unwrap_or("?"))));
                }
            }
        }
    }
}

pub fn csv_of(host: &SequenceHostSnapshot) -> (CsvSnapshot, Vec<Loss>) {
    let (rows, losses) = table_of(host);
    let records = rows.iter().map(|row| CsvRecord { fields: row.iter().map(|cell| CsvField { value: cell.text(), quoted: false }).collect() }).collect();
    (CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records }, losses)
}

pub fn host_of_csv(csv: &CsvSnapshot) -> Result<(SequenceHostSnapshot, Vec<Loss>), ExchangeError> {
    host_of_table(&csv.records.iter().map(|record| record.fields.iter().map(|field| Cell::Text(field.value.clone())).collect()).collect::<Vec<_>>())
}

pub fn tsv_of(host: &SequenceHostSnapshot) -> (TsvSnapshot, Vec<Loss>) {
    let (mut rows, mut losses) = table_of(host);
    clean(&mut rows, |found| matches!(found, '\t' | '\r' | '\n'), "sequence.exchange.separator", &mut losses);
    let records = rows.iter().map(|row| row.iter().map(Cell::text).collect()).collect();
    (TsvSnapshot { schema: STDIO_TSV_DOCUMENT_SCHEMA.into(), records, trailing_newline: true, ..TsvSnapshot::default() }, losses)
}

pub fn host_of_tsv(tsv: &TsvSnapshot) -> Result<(SequenceHostSnapshot, Vec<Loss>), ExchangeError> {
    host_of_table(&tsv.records.iter().map(|record| record.iter().cloned().map(Cell::Text).collect()).collect::<Vec<_>>())
}

pub fn xlsx_of(host: &SequenceHostSnapshot) -> Result<(XlsxSnapshot, Vec<Loss>), ExchangeError> {
    let (mut rows, mut losses) = table_of(host);
    clean(&mut rows, |found| found < ' ' && !matches!(found, '\t' | '\r' | '\n'), "sequence.exchange.control-character", &mut losses);
    let mut cells = Vec::with_capacity(rows.len() * COLUMNS.len());
    for (index, row) in rows.into_iter().enumerate() {
        let number = u32::try_from(index + 1).map_err(fail)?;
        for (column, cell) in row.into_iter().enumerate() {
            let value = match cell {
                Cell::Text(text) if text.is_empty() => continue,
                Cell::Text(text) => XlsxCellValue::InlineString(text),
                Cell::Number(found) => XlsxCellValue::Number(found),
                Cell::Bool(flag) => XlsxCellValue::Boolean(flag),
            };
            cells.push(XlsxCell { row: number, col: column as u32, value });
        }
    }
    Ok((build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: SHEET.into(), cells }], shared_strings: Vec::new() }), losses))
}

pub fn host_of_xlsx(xlsx: &XlsxSnapshot) -> Result<(SequenceHostSnapshot, Vec<Loss>), ExchangeError> {
    let workbook = xlsx.project_workbook().map_err(fail)?;
    let sheet = workbook.sheets.iter().find(|sheet| sheet.name == SHEET).or_else(|| workbook.sheets.first()).ok_or_else(|| fail("the workbook has no worksheet"))?;
    let mut losses: Vec<Loss> = workbook.sheets.iter().filter(|other| other.name != sheet.name).map(|other| Loss::new("sequence.exchange.extra-sheet", other.name.clone())).collect();
    let mut rows: std::collections::BTreeMap<u32, Vec<Cell>> = std::collections::BTreeMap::new();
    for cell in &sheet.cells {
        let mut value = &cell.value;
        if let XlsxCellValue::Formula { cached, .. } = value {
            losses.push(Loss::new("sequence.exchange.formula", format!("row {}", cell.row)));
            value = cached.as_deref().unwrap_or(&XlsxCellValue::Empty);
        }
        let found = match value {
            XlsxCellValue::Number(number) => Cell::Number(*number),
            XlsxCellValue::SharedString(index) => Cell::Text(workbook.shared_strings.get(*index).cloned().ok_or_else(|| fail(format!("row {}: missing shared string", cell.row)))?),
            XlsxCellValue::InlineString(text) | XlsxCellValue::IsoDate(text) | XlsxCellValue::Error(text) => Cell::Text(text.clone()),
            XlsxCellValue::Boolean(flag) => Cell::Bool(*flag),
            XlsxCellValue::Formula { .. } | XlsxCellValue::Empty => continue,
        };
        let column = cell.col as usize;
        if column >= 64 {
            return Err(fail("the worksheet has more than 64 columns"));
        }
        let row = rows.entry(cell.row).or_default();
        if row.len() <= column {
            row.resize(column + 1, Cell::Text(String::new()));
        }
        row[column] = found;
    }
    let (host, mut found) = host_of_table(&rows.into_values().collect::<Vec<_>>())?;
    losses.append(&mut found);
    Ok((host, losses))
}

/// 📝️ The sequence as one JSON code block.
pub fn md_blocks_of(host: &SequenceHostSnapshot) -> Vec<MdBlock> {
    vec![MdBlock::CodeBlock { info: Some("json".into()), literal: semio_framework_pack_json::to_json_string(host) }]
}

pub fn host_of_md_blocks(blocks: &[MdBlock]) -> Result<SequenceHostSnapshot, ExchangeError> {
    match blocks {
        [MdBlock::CodeBlock { info: Some(info), literal }] if info == "json" => host_of_json(literal),
        _ => Err(fail("expected one json code block")),
    }
}

pub fn json_of(host: &SequenceHostSnapshot) -> String {
    let raw = semio_framework_value::ToValue::to_value(host);
    semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&raw))
}

pub fn host_of_json(text: &str) -> Result<SequenceHostSnapshot, ExchangeError> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(fail)
}

/// 📄️ One file ready to save.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub losses: Vec<Loss>,
}

pub fn export_file(host: &SequenceHostSnapshot, format: Format) -> Result<ExportedFile, ExchangeError> {
    let (bytes, losses) = match format {
        Format::Csv => {
            let (csv, losses) = csv_of(host);
            (semio_s_artifact_stdio_csv::text::snapshot::encode_csv_with(&csv, "\r\n").into_bytes(), losses)
        }
        Format::Tsv => {
            let (tsv, losses) = tsv_of(host);
            (semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::encode_tsv(&tsv).into_bytes(), losses)
        }
        Format::Xlsx => {
            let (xlsx, losses) = xlsx_of(host)?;
            (semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&xlsx).map_err(fail)?, losses)
        }
        Format::Md => (semio_s_artifact_stdio_md::standards::v_commonmark::subsets::any::io::export::serializers::render_markdown_blocks(&md_blocks_of(host)).into_bytes(), Vec::new()),
        Format::Json => (json_of(host).into_bytes(), Vec::new()),
        Format::Txt => {
            let snapshot = neural_engine::ColdOwner::new(SequenceSnapshot::from_host_snapshot(host.clone()));
            (<SequenceSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot).into_bytes(), Vec::new())
        }
    };
    Ok(ExportedFile { name: format!("sequence.{}", format.extension()), mime: format.mime(), bytes, losses })
}

/// 📥️ The sequence a picked or dropped file holds; `name` supplies the format.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<(SequenceHostSnapshot, Vec<Loss>), ExchangeError> {
    let format = name.rsplit_once('.').and_then(|(_, extension)| Format::from_extension(extension)).ok_or_else(|| fail(format!("unsupported file: {name}")))?;
    if format == Format::Xlsx {
        let xlsx = semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).map_err(fail)?;
        return host_of_xlsx(&xlsx);
    }
    let text = std::str::from_utf8(bytes).map_err(fail)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match format {
        Format::Csv => host_of_csv(&semio_s_artifact_stdio_csv::text::snapshot::decode_csv_with(text, true)),
        Format::Tsv => host_of_tsv(&semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::decode_tsv(text)),
        Format::Md => Ok((host_of_md_blocks(&semio_s_artifact_stdio_md::standards::v_commonmark::subsets::any::io::import::deserializers::parse_markdown_blocks(text))?, Vec::new())),
        Format::Json => Ok((host_of_json(text)?, Vec::new())),
        Format::Txt => {
            let snapshot = neural_engine::ColdOwner::new(<SequenceSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| fail(format!("{error:?}")))?);
            Ok((snapshot.to_host_snapshot(), Vec::new()))
        }
        Format::Xlsx => Err(fail("unreachable format")),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
