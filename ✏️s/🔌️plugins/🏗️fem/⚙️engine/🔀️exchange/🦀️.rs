//! 🔀️ The files both FEM artifacts trade as: named tables as CSV, zipped CSV and multi-sheet XLSX, and the notices an export or import raises. Mounted by both `🚪️io` crates.

pub use semio_framework_diagnostic::notice::Notice;
use semio_framework_value::DslValue;
use semio_s_fem_model::StaticResult;
use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::{decode_csv_with, encode_csv};
use semio_s_artifact_stdio_csv::{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip, encode_zip};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::schema::snapshot::{ZipEntry, ZipSnapshot};
use semio_framework::kernel::Effect;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document;
use semio_s_artifact_stdio_dxf::DxfEntity;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioPrimitive, SemioTopology};

/// 📣️ A sentence, in English and German, about something a file cannot hold or could not be read; `code` ends its `fem.exchange.` fault code.
pub fn notice(code: &str, en: impl Into<String>, de: impl Into<String>) -> Notice {
    Notice::new(&format!("fem.exchange.{code}"), &[], en, de)
}

/// 📄️ One file ready to save, with what it could not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub notices: Vec<Notice>,
}

/// 🗃️ One named table; the first CSV record or sheet row is `columns`, an empty cell is an absent value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// 🔤️ Columns that always hold text, so an id such as `1` stays an id.
fn is_text_column(column: &str) -> bool {
    let leaf = column.rsplit('.').next().unwrap_or(column);
    matches!(leaf, "id" | "name" | "start" | "end" | "kind" | "type" | "dof" | "axis" | "case" | "node" | "element") || leaf.ends_with("Id")
}

fn flatten(prefix: &str, value: &DslValue, out: &mut Vec<(String, String)>) {
    match value {
        DslValue::Object(fields) => {
            for (key, child) in fields {
                let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                flatten(&path, child, out);
            }
        }
        DslValue::Null => {}
        DslValue::String(text) => out.push((prefix.to_owned(), text.clone())),
        other => out.push((prefix.to_owned(), semio_framework_pack_json::to_json_string(other))),
    }
}

fn parsed(column: &str, text: &str) -> DslValue {
    if !is_text_column(column) {
        if let Ok(value) = semio_framework_pack_json::from_json_str::<DslValue>(text.trim(), semio_framework_pack_json::JsonMemberPolicy::Reject) {
            return value;
        }
    }
    DslValue::String(text.to_owned())
}

fn insert(fields: &mut Vec<(String, DslValue)>, path: &str, value: DslValue) {
    match path.split_once('.') {
        None => fields.push((path.to_owned(), value)),
        Some((head, tail)) => {
            let at = fields.iter().position(|(key, _)| key == head).unwrap_or_else(|| {
                fields.push((head.to_owned(), DslValue::Object(Vec::new())));
                fields.len() - 1
            });
            if let DslValue::Object(children) = &mut fields[at].1 {
                insert(children, tail, value);
            }
        }
    }
}

impl Table {
    /// 🏗️ One row per record, one column per field path (nested records as `spring.tx`, lists as JSON), columns in first-seen order.
    pub fn from_records(name: &str, records: &[DslValue]) -> Self {
        let flat: Vec<Vec<(String, String)>> = records
            .iter()
            .map(|record| {
                let mut out = Vec::new();
                flatten("", record, &mut out);
                out
            })
            .collect();
        let mut columns: Vec<String> = Vec::new();
        for (column, _) in flat.iter().flatten() {
            if !columns.contains(column) {
                columns.push(column.clone());
            }
        }
        let rows = flat.iter().map(|record| columns.iter().map(|column| record.iter().find(|(key, _)| key == column).map(|(_, value)| value.clone()).unwrap_or_default()).collect()).collect();
        Self { name: name.to_owned(), columns, rows }
    }

    /// 🧩️ The inverse of [`Table::from_records`]: one JSON object per row.
    pub fn records(&self) -> Vec<DslValue> {
        self.rows
            .iter()
            .map(|row| {
                let mut fields = Vec::new();
                for (column, text) in self.columns.iter().zip(row) {
                    if !text.is_empty() {
                        insert(&mut fields, column, parsed(column, text));
                    }
                }
                DslValue::Object(fields)
            })
            .collect()
    }

    /// 📊️ The table as RFC 4180 text through stdio's writer.
    pub fn csv(&self) -> String {
        let record = |values: &[String]| CsvRecord { fields: values.iter().map(|value| CsvField { value: value.clone(), quoted: false }).collect() };
        let records = std::iter::once(&self.columns).chain(&self.rows).map(|values| record(values)).collect();
        encode_csv(&CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records })
    }

    fn from_grid(name: &str, mut grid: Vec<Vec<String>>) -> Self {
        if grid.is_empty() {
            return Self { name: name.to_owned(), ..Self::default() };
        }
        let columns: Vec<String> = grid.remove(0).into_iter().map(|column| column.trim().trim_start_matches('\u{feff}').to_owned()).collect();
        for row in &mut grid {
            row.resize(columns.len(), String::new());
        }
        grid.retain(|row| row.iter().any(|cell| !cell.is_empty()));
        Self { name: name.to_owned(), columns, rows: grid }
    }

    fn from_csv(name: &str, text: &str) -> Self {
        let grid = decode_csv_with(text, true).records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect();
        Self::from_grid(name, grid)
    }
}

fn object(fields: Vec<(&str, DslValue)>) -> DslValue {
    DslValue::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn text_of<'a>(value: &'a DslValue, key: &str) -> &'a str {
    value.get(key).and_then(DslValue::as_str).unwrap_or_default()
}

/// 🗂️ The input tables of a model: one per entity list, `loads` (with their `case`) split out of `loadCases`, and a one-row table per settings record.
pub fn model_tables(model: &DslValue) -> Vec<Table> {
    let DslValue::Object(fields) = model else { return Vec::new() };
    let mut tables = Vec::new();
    for (key, value) in fields {
        match value {
            DslValue::Array(records) if key == "loadCases" => {
                let mut cases = Vec::new();
                let mut loads = Vec::new();
                for record in records {
                    let DslValue::Object(members) = record else { continue };
                    cases.push(DslValue::Object(members.iter().filter(|(name, _)| name != "loads").cloned().collect()));
                    for load in record.get("loads").and_then(DslValue::as_array).into_iter().flatten() {
                        let DslValue::Object(load_members) = load else { continue };
                        let mut row = vec![("case".to_owned(), DslValue::String(text_of(record, "id").to_owned()))];
                        row.extend(load_members.iter().cloned());
                        loads.push(DslValue::Object(row));
                    }
                }
                tables.push(Table::from_records(key, &cases));
                tables.push(Table::from_records("loads", &loads));
            }
            DslValue::Array(records) => tables.push(Table::from_records(key, records)),
            DslValue::Object(_) => tables.push(Table::from_records(key, std::slice::from_ref(value))),
            _ => {}
        }
    }
    tables
}

/// 🔀️ `model` with every list the tables name replaced by their rows; lists without a table stay. Unknown tables are reported.
pub fn merged_model(model: &DslValue, tables: &[Table]) -> Result<(DslValue, Vec<Notice>), Notice> {
    let DslValue::Object(fields) = model else { return Err(notice("model", "The model is not a record.", "Das Modell ist kein Datensatz.")) };
    let mut fields = fields.clone();
    let mut notices = Vec::new();
    let mut read = 0;
    for table in tables.iter().filter(|table| table.name != "loads") {
        let records = table.records();
        let settings = matches!(table.name.as_str(), "analysis" | "mesh");
        let at = fields.iter().position(|(key, _)| *key == table.name);
        match at {
            Some(at) if table.name == "loadCases" => {
                let before = fields[at].1.as_array().cloned().unwrap_or_default();
                let cases = records
                    .into_iter()
                    .map(|record| {
                        let loads = before.iter().find(|case| text_of(case, "id") == text_of(&record, "id")).and_then(|case| case.get("loads")).cloned().unwrap_or(DslValue::Array(Vec::new()));
                        let DslValue::Object(mut members) = record else { return record };
                        members.push(("loads".to_owned(), loads));
                        DslValue::Object(members)
                    })
                    .collect();
                fields[at].1 = DslValue::Array(cases);
            }
            Some(at) if settings => {
                if let Some(record) = records.into_iter().next() {
                    fields[at].1 = record;
                }
            }
            Some(at) if matches!(fields[at].1, DslValue::Array(_)) => fields[at].1 = DslValue::Array(records),
            None if settings => fields.extend(records.into_iter().next().map(|record| (table.name.clone(), record))),
            _ => {
                notices.push(notice("unknown-table", format!("Table \"{}\" is not part of this model and was not read.", table.name), format!("Die Tabelle \"{}\" gehört nicht zu diesem Modell und wurde nicht gelesen.", table.name)));
                continue;
            }
        }
        read += 1;
    }
    if let Some(table) = tables.iter().find(|table| table.name == "loads") {
        let at = fields.iter().position(|(key, _)| key == "loadCases").ok_or_else(|| notice("model", "The model has no load cases.", "Das Modell hat keine Lastfälle."))?;
        let mut cases = fields[at].1.as_array().cloned().unwrap_or_default();
        for case in &mut cases {
            if let DslValue::Object(members) = case {
                members.retain(|(key, _)| key != "loads");
                members.push(("loads".to_owned(), DslValue::Array(Vec::new())));
            }
        }
        for record in table.records() {
            let DslValue::Object(mut members) = record else { continue };
            let case = members.iter().position(|(key, _)| key == "case").and_then(|at| members.remove(at).1.as_str().map(str::to_owned)).unwrap_or_default();
            let slot = cases.iter_mut().find(|candidate| text_of(candidate, "id") == case).ok_or_else(|| notice("load-case", format!("A load names the load case \"{case}\", which the model does not have."), format!("Eine Last nennt den Lastfall \"{case}\", den das Modell nicht hat.")))?;
            if let DslValue::Object(case_members) = slot {
                if let Some((_, DslValue::Array(loads))) = case_members.iter_mut().find(|(key, _)| key == "loads") {
                    loads.push(DslValue::Object(members));
                }
            }
        }
        fields[at].1 = DslValue::Array(cases);
        read += 1;
    }
    if read == 0 {
        return Err(notice("no-table", "The file holds no table of this model (for example nodes, elements, materials, sections, supports or loads).", "Die Datei enthält keine Tabelle dieses Modells (zum Beispiel nodes, elements, materials, sections, supports oder loads)."));
    }
    Ok((DslValue::Object(fields), notices))
}

/// 📈️ Displacements, reactions, member forces and stresses of every solved case, in SI units and global axes.
pub fn result_tables(cases: &[(String, &StaticResult)]) -> Vec<Table> {
    let mut displacements = Vec::new();
    let mut reactions = Vec::new();
    let mut forces = Vec::new();
    let mut stresses = Vec::new();
    for (case, result) in cases {
        let case = || DslValue::String(case.clone());
        for entry in &result.displacements {
            let mut row = vec![("case", case()), ("node", DslValue::String(entry.node_id.clone()))];
            row.extend(["ux", "uy", "uz", "rx", "ry", "rz"].into_iter().zip(entry.values).map(|(name, value)| (name, DslValue::float(value))));
            displacements.push(object(row));
        }
        for entry in &result.reactions {
            reactions.push(object(vec![("case", case()), ("node", DslValue::String(entry.node_id.clone())), ("dof", semio_framework_value::ToValue::to_value(&entry.dof)), ("value", DslValue::float(entry.value))]));
        }
        for (element, value) in &result.elements {
            let value = semio_framework_value::ToValue::to_value(value);
            let head = |point: usize| vec![("case".to_owned(), case()), ("element".to_owned(), DslValue::String(element.clone())), ("kind".to_owned(), DslValue::String(text_of(&value, "kind").to_owned())), ("point".to_owned(), DslValue::float(point as f64))];
            let points = |key: &str| value.get(key).and_then(DslValue::as_array).cloned();
            if let Some(n) = value.get("n") {
                let mut row = head(0);
                row.push(("n".to_owned(), n.clone()));
                forces.push(DslValue::Object(row));
            }
            for (key, into) in [("stations", &mut forces), ("gauss", &mut stresses)] {
                for (point, entry) in points(key).into_iter().flatten().enumerate() {
                    let mut row = head(point);
                    if let DslValue::Object(members) = entry {
                        row.extend(members);
                    }
                    into.push(DslValue::Object(row));
                }
            }
        }
    }
    [("displacements", displacements), ("reactions", reactions), ("memberForces", forces), ("stresses", stresses)].into_iter().filter(|(name, rows)| *name != "stresses" || !rows.is_empty()).map(|(name, rows)| Table::from_records(name, &rows)).collect()
}

/// 📗️ One workbook with one sheet per table.
pub fn xlsx_bytes(tables: &[Table]) -> Result<Vec<u8>, Notice> {
    let sheets = tables
        .iter()
        .map(|table| {
            let header = table.columns.iter().enumerate().map(|(col, name)| XlsxCell { row: 1, col: col as u32, value: XlsxCellValue::InlineString(name.clone()) });
            let body = table.rows.iter().enumerate().flat_map(|(index, row)| {
                row.iter().enumerate().filter(|(_, text)| !text.is_empty()).map(move |(col, text)| {
                    let number = (!is_text_column(&table.columns[col])).then(|| text.parse::<f64>().ok().filter(|number| number.is_finite())).flatten();
                    XlsxCell { row: index as u32 + 2, col: col as u32, value: number.map_or_else(|| XlsxCellValue::InlineString(text.clone()), XlsxCellValue::Number) }
                })
            });
            XlsxSheet { name: table.name.clone(), cells: header.chain(body).collect() }
        })
        .collect();
    let workbook = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() });
    encode_xlsx(&workbook).map_err(|error| notice("xlsx", format!("XLSX: {error}"), format!("XLSX: {error}")))
}

/// 🗜️ One ZIP with one `<table>.csv` per table.
pub fn csv_zip_bytes(tables: &[Table]) -> Result<Vec<u8>, Notice> {
    let mut zip = ZipSnapshot::default();
    zip.entries = tables.iter().map(|table| ZipEntry { name: format!("{}.csv", table.name), data: table.csv().into_bytes(), ..ZipEntry::default() }).collect();
    encode_zip(&zip).map_err(|error| notice("zip", format!("ZIP: {error}"), format!("ZIP: {error}")))
}

/// 🔪️ The file stem and lower-case extension of a file name or path.
pub fn split_name(name: &str) -> (&str, String) {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match name.rsplit_once('.') {
        Some((stem, extension)) => (stem, extension.to_ascii_lowercase()),
        None => (name, String::new()),
    }
}

fn utf8(bytes: &[u8]) -> Result<&str, Notice> {
    std::str::from_utf8(bytes).map_err(|_| notice("utf-8", "The CSV file is not UTF-8 text.", "Die CSV-Datei ist kein UTF-8-Text."))
}

fn xlsx_tables(bytes: &[u8]) -> Result<Vec<Table>, Notice> {
    let refusal = |error: String| notice("xlsx", format!("The workbook cannot be read: {error}"), format!("Die Arbeitsmappe kann nicht gelesen werden: {error}"));
    let workbook = decode_xlsx(bytes).map_err(|error| refusal(error.to_string()))?.project_workbook().map_err(|error| refusal(error.to_string()))?;
    Ok(workbook
        .sheets
        .iter()
        .map(|sheet| {
            let rows = sheet.cells.iter().map(|cell| cell.row as usize).max().unwrap_or(0);
            let cols = sheet.cells.iter().map(|cell| cell.col as usize + 1).max().unwrap_or(0);
            let mut grid = vec![vec![String::new(); cols]; rows];
            for cell in &sheet.cells {
                let text = |value: &XlsxCellValue| match value {
                    XlsxCellValue::Number(number) => number.to_string(),
                    XlsxCellValue::SharedString(index) => workbook.shared_strings.get(*index).cloned().unwrap_or_default(),
                    XlsxCellValue::InlineString(text) | XlsxCellValue::IsoDate(text) | XlsxCellValue::Error(text) => text.clone(),
                    XlsxCellValue::Boolean(flag) => flag.to_string(),
                    XlsxCellValue::Formula { .. } | XlsxCellValue::Empty => String::new(),
                };
                let value = match &cell.value {
                    XlsxCellValue::Formula { cached: Some(cached), .. } => text(cached),
                    value => text(value),
                };
                if let Some(slot) = grid.get_mut((cell.row as usize).wrapping_sub(1)).and_then(|row| row.get_mut(cell.col as usize)) {
                    *slot = value;
                }
            }
            Table::from_grid(&sheet.name, grid)
        })
        .collect())
}

/// 📥️ The tables of a `.csv`, `.zip` of CSV files or `.xlsx`; a CSV table is named after its file.
pub fn read_tables(name: &str, bytes: &[u8]) -> Result<Vec<Table>, Notice> {
    let (stem, extension) = split_name(name);
    match extension.as_str() {
        "csv" => Ok(vec![Table::from_csv(stem, utf8(bytes)?)]),
        "xlsx" => xlsx_tables(bytes),
        "zip" => {
            let archive = decode_zip(bytes).map_err(|error| notice("zip", format!("The ZIP cannot be read: {error}"), format!("Das ZIP kann nicht gelesen werden: {error}")))?;
            archive.entries.iter().filter(|entry| split_name(&entry.name).1 == "csv").map(|entry| Ok(Table::from_csv(split_name(&entry.name).0, utf8(&entry.data)?))).collect()
        }
        other => Err(notice("format", format!("A .{other} file holds no tables."), format!("Eine .{other}-Datei enthält keine Tabellen."))),
    }
}

/// ➖️ One straight line read from a drawing file, on its layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub layer: String,
}

/// 📐️ Every straight segment of an R12 DXF: lines and polyline edges; curved and other entities are counted in a notice.
pub fn dxf_segments(bytes: &[u8]) -> Result<(Vec<Segment>, Vec<Notice>), Notice> {
    let refusal = |error: String| notice("dxf", format!("The DXF cannot be read: {error}"), format!("Die DXF-Datei kann nicht gelesen werden: {error}"));
    let drawing = parse_dxf_document(std::str::from_utf8(bytes).map_err(|error| refusal(error.to_string()))?).map_err(refusal)?;
    let mut segments = Vec::new();
    let mut skipped = 0usize;
    let mut chords = false;
    let mut chain = |points: Vec<[f64; 3]>, closed: bool, layer: &str| {
        let edges = points.len().saturating_sub(1) + usize::from(closed && points.len() > 2);
        segments.extend((0..edges).map(|at| Segment { from: points[at], to: points[(at + 1) % points.len()], layer: layer.to_owned() }));
    };
    for entity in &drawing.entities {
        match entity {
            DxfEntity::Line(line) => chain(vec![line.start, line.end], false, &line.layer),
            DxfEntity::Polyline(polyline) => {
                chords |= polyline.vertices.iter().any(|vertex| vertex.bulge != 0.0);
                chain(polyline.vertices.iter().map(|vertex| [vertex.x, vertex.y, vertex.z]).collect(), polyline.closed, &polyline.layer);
            }
            DxfEntity::LwPolyline(polyline) => {
                chords |= polyline.vertices.iter().any(|vertex| vertex.bulge != 0.0);
                chain(polyline.vertices.iter().map(|vertex| [vertex.x, vertex.y, polyline.elevation]).collect(), polyline.closed, &polyline.layer);
            }
            _ => skipped += 1,
        }
    }
    let mut notices = Vec::new();
    if skipped > 0 {
        notices.push(notice("skipped-entities", format!("{skipped} entities that are not straight lines were not read."), format!("{skipped} Elemente, die keine geraden Linien sind, wurden nicht gelesen.")));
    }
    if chords {
        notices.push(notice("chords", "Curved polyline edges were read as straight members.", "Gebogene Polylinienkanten wurden als gerade Stäbe gelesen."));
    }
    Ok((segments, notices))
}

/// 🕸️ The joints and members of a line model: endpoints closer than a millionth of the model size share one node, zero-length lines are dropped.
/// A segment on a layer `bars`, `beams` or `frames` restricts the model to those layers; the flag of a member says it came from `bars`.
pub struct LineModel {
    pub nodes: Vec<[f64; 3]>,
    pub members: Vec<(usize, usize, bool)>,
}

pub fn line_model(segments: &[Segment]) -> Result<LineModel, Notice> {
    let named = |segment: &&Segment| matches!(segment.layer.to_ascii_lowercase().as_str(), "bars" | "beams" | "frames");
    let restricted = segments.iter().any(|segment| named(&segment));
    let annotation = |segment: &Segment| matches!(segment.layer.to_ascii_lowercase().as_str(), "regions" | "supports" | "loads" | "nodes" | "labels");
    let extent = segments.iter().flat_map(|segment| segment.from.iter().chain(&segment.to)).fold(0.0f64, |max, value| max.max(value.abs()));
    let tolerance = extent.max(1.0) * 1e-6;
    let mut model = LineModel { nodes: Vec::new(), members: Vec::new() };
    let mut joint = |nodes: &mut Vec<[f64; 3]>, point: [f64; 3]| {
        nodes.iter().position(|node| node.iter().zip(point).all(|(a, b)| (a - b).abs() <= tolerance)).unwrap_or_else(|| {
            nodes.push(point);
            nodes.len() - 1
        })
    };
    for segment in segments.iter().filter(|segment| if restricted { named(segment) } else { !annotation(segment) }) {
        let (start, end) = (joint(&mut model.nodes, segment.from), joint(&mut model.nodes, segment.to));
        if start != end {
            model.members.push((start, end, segment.layer.eq_ignore_ascii_case("bars")));
        }
    }
    if model.members.is_empty() {
        return Err(notice("no-lines", "The file holds no straight lines to make members of.", "Die Datei enthält keine geraden Linien für Stäbe."));
    }
    Ok(model)
}

/// 🧱️ A member drawn as a square prism with its section area, between `from` and `to`.
pub fn member_prism(id: &str, from: [f64; 3], to: [f64; 3], area: f64) -> Option<SemioMesh> {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let unit = |a: [f64; 3]| {
        let length = a.iter().map(|value| value * value).sum::<f64>().sqrt();
        (length > 0.0).then(|| a.map(|value| value / length))
    };
    let axis = unit(sub(to, from))?;
    let side = (area > 0.0).then(|| area.sqrt() / 2.0)?;
    let u = unit(cross(axis, [0.0, 0.0, 1.0])).or_else(|| unit(cross(axis, [0.0, 1.0, 0.0])))?;
    let v = cross(axis, u);
    let corner = |end: [f64; 3], s: f64, t: f64| SemioPoint3 { x: end[0] + side * (s * u[0] + t * v[0]), y: end[1] + side * (s * u[1] + t * v[1]), z: end[2] + side * (s * u[2] + t * v[2]) };
    let positions = [from, to].iter().flat_map(|end| [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t)| corner(*end, s, t))).collect();
    let indices = vec![0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];
    Some(SemioMesh { id: id.to_owned(), primitives: vec![SemioPrimitive { id: format!("{id}-surface"), topology: SemioTopology::Triangles, positions, indices, ..Default::default() }] })
}

/// 📏️ The largest file the picker or a drop hands over.
pub const IMPORT_FILE_RAW_BYTES: u32 = 4 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const IMPORT_FILE_BYTES: usize = (IMPORT_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 📦️ The file-open request id the shell echoes back on `importMediaFile`.
pub const IMPORT_FILE_OPEN_REQUEST: u64 = 1_311;

/// 📁️ The file picker that answers with `importMediaFile`.
pub fn open_effect(extensions: &[&str]) -> Effect {
    Effect::RequestFileOpen { max_file_bytes: Some(IMPORT_FILE_RAW_BYTES), req: semio_plugin::RequestId(IMPORT_FILE_OPEN_REQUEST), accept: extensions.join(","), read_as: Some("dataUrl".into()), import_action: "importMediaFile".into(), multiple: false, args: None }
}

/// 📥️ The file the shell opened, raw text or a `data:…;base64,…` url, as bytes.
pub fn opened_bytes(payload: &str) -> Result<Vec<u8>, Notice> {
    let refusal = || notice("unreadable", "The opened file cannot be read.", "Die geöffnete Datei kann nicht gelesen werden.");
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(refusal)?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|_| refusal())
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 📤️ The download of one exported file: text stays text, everything else travels as base64.
pub fn download_effect(file: ExportedFile) -> Effect {
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }
}

/// 📣️ One message naming everything a conversion left out, in the window's language.
pub fn notify_effect(notices: &[Notice], german: bool) -> Option<Effect> {
    let message = notices.iter().map(|notice| if german { notice.text.de.as_str() } else { notice.text.en.as_str() }).collect::<Vec<_>>().join(" ");
    (!message.is_empty()).then_some(Effect::Notify { message })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
