//! 📊️ The curation as tables, shared by every csv, tsv, xlsx and editor hop: the `curated` table (one row per curated kind: id, count and
//! read-only catalogue columns) and the `stock` table (the catalogue's attributes). Import merges `count` by `objectId`; every other column is read-only,
//! because the curation has mutations for its selection only — a row can never add or change a stock kind.

use crate::standards::v1::subsets::any::schema::domain::{curation_decision_for_set, CurationDecision};
use crate::{CuratedItem, CurationSnapshot, GeometryRecipe, ObjectKind};
use semio_plugin::Locale;
use std::collections::{BTreeMap, BTreeSet};

/// 📥️ The stdio formats the curation imports.
pub const CURATION_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.txt", "stdio.xlsx", "stdio.zip"];
/// 📤️ The stdio formats the curation exports.
pub const CURATION_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.txt", "stdio.xlsx", "stdio.zip"];
/// 🧺️ The worksheet and table name of the curated selection.
pub const CURATED_SHEET: &str = "curated";
/// 🗃️ The worksheet and table name of the stock catalogue.
pub const STOCK_SHEET: &str = "stock";
/// 🔑️ The column a row is matched by.
pub const OBJECT_ID_COLUMN: &str = "objectId";
/// 🔢️ The one column an import writes.
pub const COUNT_COLUMN: &str = "count";
/// 🧾️ The header of the curated table.
pub const CURATED_COLUMNS: [&str; 6] = [OBJECT_ID_COLUMN, COUNT_COLUMN, "name", "moduleId", "typology", "availability"];
/// 🧾️ The header of the stock table.
pub const STOCK_COLUMNS: [&str; 13] = [OBJECT_ID_COLUMN, "name", "moduleId", "typology", "availability", "geometry", "width", "height", "depth", "thickness", "profile", "url", "extent"];
const TYPOLOGY_SEPARATOR: &str = "/";

/// 🚧️ Why a column, row or cell of a table is not carried over as written.
#[derive(Clone, Debug, PartialEq)]
pub enum TableProblem {
    MissingColumn(&'static str),
    UnknownColumn(String),
    IgnoredSheet(String),
    MissingId,
    UnknownObject(String),
    NewStockObject(String),
    Duplicate(String),
    BadNumber { column: &'static str, value: String },
    BadGeometry(String),
    Clamped { object_id: String, count: u32, availability: u32 },
    ReadOnly { object_id: String, column: &'static str },
    ControlCharacter { object_id: String, column: &'static str },
    CatalogueLeftOut(usize),
    MeshLeftOut(usize),
}

/// 🩺️ One [`TableProblem`] at its spreadsheet row (the header is row 1) of its sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct TableIssue {
    pub sheet: &'static str,
    pub row: Option<usize>,
    pub problem: TableProblem,
}

impl TableIssue {
    /// 🏷️ The stable diagnostic code of the problem.
    pub fn code(&self) -> &'static str {
        match self.problem {
            TableProblem::MissingColumn(_) => "sourcing.table.missing-column",
            TableProblem::UnknownColumn(_) => "sourcing.table.unknown-column",
            TableProblem::IgnoredSheet(_) => "sourcing.table.ignored-sheet",
            TableProblem::MissingId => "sourcing.table.missing-id",
            TableProblem::UnknownObject(_) => "sourcing.table.unknown-object",
            TableProblem::NewStockObject(_) => "sourcing.table.new-stock-object",
            TableProblem::Duplicate(_) => "sourcing.table.duplicate",
            TableProblem::BadNumber { .. } => "sourcing.table.bad-number",
            TableProblem::BadGeometry(_) => "sourcing.table.bad-geometry",
            TableProblem::Clamped { .. } => "sourcing.table.clamped",
            TableProblem::ReadOnly { .. } => "sourcing.table.read-only",
            TableProblem::ControlCharacter { .. } => "sourcing.table.control-character",
            TableProblem::CatalogueLeftOut(_) => "sourcing.table.catalogue-left-out",
            TableProblem::MeshLeftOut(_) => "sourcing.table.mesh-left-out",
        }
    }

    /// 🗣️ The problem as one sentence in `locale`, prefixed by sheet and row.
    pub fn text(&self, locale: Locale) -> String {
        let de = matches!(locale, Locale::De);
        let detail = match &self.problem {
            TableProblem::MissingColumn(column) => if de { format!("Spalte „{column}“ fehlt; nichts wurde übernommen") } else { format!("column \"{column}\" is missing; nothing was imported") },
            TableProblem::UnknownColumn(column) => if de { format!("unbekannte Spalte „{column}“ wird nicht übernommen") } else { format!("unknown column \"{column}\" is not imported") },
            TableProblem::IgnoredSheet(name) => if de { format!("Tabellenblatt „{name}“ wird nicht übernommen") } else { format!("worksheet \"{name}\" is not imported") },
            TableProblem::MissingId => if de { "Zeile ohne objectId übersprungen".into() } else { "row without objectId skipped".into() },
            TableProblem::UnknownObject(id) => if de { format!("Objekt „{id}“ ist nicht im Bestand; Zeile übersprungen") } else { format!("object \"{id}\" is not in the stock; row skipped") },
            TableProblem::NewStockObject(id) => if de { format!("Bestandsobjekt „{id}“ kann nicht über eine Tabelle angelegt werden") } else { format!("stock object \"{id}\" cannot be created from a table") },
            TableProblem::Duplicate(id) => if de { format!("Objekt „{id}“ steht schon weiter oben; Zeile übersprungen") } else { format!("object \"{id}\" already appears above; row skipped") },
            TableProblem::BadNumber { column, value } => if de { format!("„{value}“ in Spalte „{column}“ ist keine gültige Zahl; Zeile übersprungen") } else { format!("\"{value}\" in column \"{column}\" is not a valid number; row skipped") },
            TableProblem::BadGeometry(value) => if de { format!("Geometrie „{value}“ ist unbekannt; Zeile übersprungen") } else { format!("geometry \"{value}\" is unknown; row skipped") },
            TableProblem::Clamped { object_id, count, availability } => if de { format!("Anzahl {count} von „{object_id}“ übersteigt die Verfügbarkeit; auf {availability} begrenzt") } else { format!("count {count} of \"{object_id}\" exceeds its availability; limited to {availability}") },
            TableProblem::ReadOnly { object_id, column } => if de { format!("Spalte „{column}“ von „{object_id}“ ist schreibgeschützt; Änderung ignoriert") } else { format!("column \"{column}\" of \"{object_id}\" is read-only; change ignored") },
            TableProblem::ControlCharacter { object_id, column } => if de { format!("Tabulator oder Zeilenumbruch in Spalte „{column}“ von „{object_id}“ durch Leerzeichen ersetzt") } else { format!("tab or line break in column \"{column}\" of \"{object_id}\" replaced by a space") },
            TableProblem::CatalogueLeftOut(count) => if de { format!("der Bestand ({count} Objektarten) ist in diesem Format nicht enthalten; nur die Kuratierung wurde geschrieben") } else { format!("the stock ({count} object kinds) is not held by this format; only the curation was written") },
            TableProblem::MeshLeftOut(count) => if de { format!("Netzgeometrie von {count} Objektarten ist in einer Tabelle nicht darstellbar") } else { format!("mesh geometry of {count} object kinds cannot be held in a table") },
        };
        match self.row {
            Some(row) if de => format!("{} Zeile {row}: {detail}", self.sheet),
            Some(row) => format!("{} row {row}: {detail}", self.sheet),
            None => format!("{}: {detail}", self.sheet),
        }
    }

    /// 🧾️ The problem as an io diagnostic, worded in both languages because a hop has no locale.
    pub fn diagnostic(&self) -> semio_framework_diagnostic::Diagnostic {
        semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new(self.code()), severity: semio_framework_diagnostic::Severity::Warning, span: Default::default(), message: format!("{} / {}", self.text(Locale::En), self.text(Locale::De)), expected: None, scope: Default::default() }
    }
}

/// 🗂️ What a file holds: the curated table and, where the format carries one, the stock table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurationTables {
    pub curated: Vec<Vec<String>>,
    pub stock: Option<Vec<Vec<String>>>,
    pub issues: Vec<TableIssue>,
}

fn described(kind: &ObjectKind) -> [(&'static str, String); 4] {
    [("name", kind.name.clone()), ("moduleId", kind.module_id.clone()), ("typology", kind.typology_path.join(TYPOLOGY_SEPARATOR)), ("availability", kind.availability.to_string())]
}

fn kinds_by_id(document: &CurationSnapshot) -> BTreeMap<String, ObjectKind> {
    crate::stock_of(document).into_iter().map(|kind| (kind.id.clone(), kind)).collect()
}

fn header(columns: &[&str]) -> Vec<String> {
    columns.iter().map(|column| (*column).to_string()).collect()
}

/// 📤️ The curated table of `document`, in selection order.
pub fn curated_table(document: &CurationSnapshot) -> Vec<Vec<String>> {
    let kinds = kinds_by_id(document);
    let rows = document.curated.iter().map(|item| {
        let described = kinds.get(&item.object_id).map(described);
        let mut row = vec![item.object_id.clone(), item.count.to_string()];
        row.extend((0..4).map(|index| described.as_ref().map_or_else(String::new, |values| values[index].1.clone())));
        row
    });
    std::iter::once(header(&CURATED_COLUMNS)).chain(rows).collect()
}

fn geometry_cells(geometry: &GeometryRecipe) -> [String; 8] {
    let mut cells: [String; 8] = Default::default();
    let [kind, width, height, depth, thickness, profile, url, extent] = &mut cells;
    *kind = match geometry {
        GeometryRecipe::Box { width: w, height: h, depth: d } => {
            (*width, *height, *depth) = (w.to_string(), h.to_string(), d.to_string());
            "box"
        }
        GeometryRecipe::Frame { width: w, height: h, depth: d, profile: p } => {
            (*width, *height, *depth, *profile) = (w.to_string(), h.to_string(), d.to_string(), p.to_string());
            "frame"
        }
        GeometryRecipe::Slab { width: w, depth: d, thickness: t } => {
            (*width, *depth, *thickness) = (w.to_string(), d.to_string(), t.to_string());
            "slab"
        }
        GeometryRecipe::Mesh { .. } => "mesh",
        GeometryRecipe::Glb { url: u, extent: e } => {
            (*url, *extent) = (u.clone(), e.to_string());
            "glb"
        }
    }
    .to_string();
    cells
}

/// 📤️ The stock table of `document`, in catalogue order, with the mesh recipes a table cannot hold reported.
pub fn stock_table(document: &CurationSnapshot) -> (Vec<Vec<String>>, Vec<TableIssue>) {
    let stock = crate::stock_of(document);
    let meshes = stock.iter().filter(|kind| matches!(*kind.geometry, GeometryRecipe::Mesh { .. })).count();
    let rows = stock.iter().map(|kind| {
        let mut row = vec![kind.id.clone()];
        row.extend(described(kind).into_iter().map(|(_, value)| value));
        row.extend(geometry_cells(&kind.geometry));
        row
    });
    let issues = (meshes > 0).then_some(TableIssue { sheet: STOCK_SHEET, row: None, problem: TableProblem::MeshLeftOut(meshes) }).into_iter().collect();
    (std::iter::once(header(&STOCK_COLUMNS)).chain(rows).collect(), issues)
}

/// 🧾️ A table read by header name: every known column's index, unknown columns reported.
struct Columns<'a> {
    at: BTreeMap<&'static str, usize>,
    rows: &'a [Vec<String>],
}

impl<'a> Columns<'a> {
    fn read(table: &'a [Vec<String>], sheet: &'static str, known: &[&'static str], required: &[&'static str], issues: &mut Vec<TableIssue>) -> Option<Self> {
        let mut at = BTreeMap::new();
        for (index, name) in table.first().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
            let name = name.trim_start_matches('\u{feff}').trim();
            match known.iter().find(|column| column.eq_ignore_ascii_case(name)) {
                Some(column) if !at.contains_key(column) => {
                    at.insert(*column, index);
                }
                _ if name.is_empty() => {}
                _ => issues.push(TableIssue { sheet, row: Some(1), problem: TableProblem::UnknownColumn(name.to_string()) }),
            }
        }
        let mut complete = true;
        for column in required.iter().filter(|column| !at.contains_key(**column)) {
            issues.push(TableIssue { sheet, row: Some(1), problem: TableProblem::MissingColumn(column) });
            complete = false;
        }
        complete.then(|| Self { at, rows: table.get(1..).unwrap_or_default() })
    }

    fn cell<'r>(&self, row: &'r [String], column: &str) -> &'r str {
        self.at.get(column).and_then(|index| row.get(*index)).map_or("", |value| value.trim())
    }

    fn records(&self) -> impl Iterator<Item = (usize, &'a [String])> {
        self.rows.iter().enumerate().filter(|(_, row)| row.iter().any(|value| !value.trim().is_empty())).map(|(index, row)| (index + 2, row.as_slice()))
    }
}

/// 🔢️ A whole non-negative number, as typed or as a spreadsheet prints it (`3`, `3.0`).
fn whole_number(value: &str) -> Option<u32> {
    let number: f64 = value.parse().ok()?;
    (number.fract() == 0.0 && number >= 0.0 && number <= f64::from(u32::MAX)).then_some(number as u32)
}

/// 🔎️ One usable row of the curated table.
#[derive(Clone, Debug, PartialEq)]
pub struct CuratedRow {
    pub row: usize,
    pub item: CuratedItem,
    pub described: Vec<(&'static str, String)>,
}

/// 📖️ Reads a curated table by header name; an unusable row is skipped and reported.
pub fn read_curated_table(table: &[Vec<String>]) -> (Vec<CuratedRow>, Vec<TableIssue>) {
    let mut issues = Vec::new();
    let mut rows = Vec::new();
    let Some(columns) = Columns::read(table, CURATED_SHEET, &CURATED_COLUMNS, &[OBJECT_ID_COLUMN, COUNT_COLUMN], &mut issues) else { return (rows, issues) };
    let mut seen = BTreeSet::new();
    for (row, cells) in columns.records() {
        let id = columns.cell(cells, OBJECT_ID_COLUMN);
        let count = columns.cell(cells, COUNT_COLUMN);
        let mut skip = |problem| issues.push(TableIssue { sheet: CURATED_SHEET, row: Some(row), problem });
        if id.is_empty() {
            skip(TableProblem::MissingId);
        } else if let Some(count) = whole_number(count) {
            if seen.insert(id.to_string()) {
                let described = CURATED_COLUMNS[2..].iter().map(|column| (*column, columns.cell(cells, column).to_string())).filter(|(_, value)| !value.is_empty()).collect();
                rows.push(CuratedRow { row, item: CuratedItem { object_id: id.to_string(), count }, described });
            } else {
                skip(TableProblem::Duplicate(id.to_string()));
            }
        } else {
            skip(TableProblem::BadNumber { column: COUNT_COLUMN, value: count.to_string() });
        }
    }
    (rows, issues)
}

fn geometry_of(columns: &Columns<'_>, cells: &[String]) -> Result<GeometryRecipe, TableProblem> {
    let number = |column: &'static str| {
        let value = columns.cell(cells, column);
        value.parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| TableProblem::BadNumber { column, value: value.to_string() })
    };
    Ok(match columns.cell(cells, "geometry") {
        "box" => GeometryRecipe::Box { width: number("width")?, height: number("height")?, depth: number("depth")? },
        "frame" => GeometryRecipe::Frame { width: number("width")?, height: number("height")?, depth: number("depth")?, profile: number("profile")? },
        "slab" => GeometryRecipe::Slab { width: number("width")?, depth: number("depth")?, thickness: number("thickness")? },
        "glb" => GeometryRecipe::Glb { url: columns.cell(cells, "url").to_string(), extent: number("extent")? },
        other => return Err(TableProblem::BadGeometry(other.to_string())),
    })
}

/// 📖️ The stock kinds a stock table describes completely — what a hop without a base document can rebuild.
pub fn read_stock_table(table: &[Vec<String>]) -> (Vec<ObjectKind>, Vec<TableIssue>) {
    let mut issues = Vec::new();
    let mut kinds: Vec<ObjectKind> = Vec::new();
    let Some(columns) = Columns::read(table, STOCK_SHEET, &STOCK_COLUMNS, &[OBJECT_ID_COLUMN, "availability", "geometry"], &mut issues) else { return (kinds, issues) };
    let mut seen = BTreeSet::new();
    for (row, cells) in columns.records() {
        let id = columns.cell(cells, OBJECT_ID_COLUMN).to_string();
        let availability = columns.cell(cells, "availability");
        let kind = if id.is_empty() {
            Err(TableProblem::MissingId)
        } else if !seen.insert(id.clone()) {
            Err(TableProblem::Duplicate(id.clone()))
        } else {
            whole_number(availability).ok_or_else(|| TableProblem::BadNumber { column: "availability", value: availability.to_string() }).and_then(|availability| {
                let typology_path = columns.cell(cells, "typology").split(TYPOLOGY_SEPARATOR).filter(|segment| !segment.is_empty()).map(str::to_string).collect();
                Ok(ObjectKind { id: id.clone(), name: columns.cell(cells, "name").to_string(), module_id: columns.cell(cells, "moduleId").to_string(), typology_path, availability, geometry: Box::new(geometry_of(&columns, cells)?) })
            })
        };
        match kind {
            Ok(kind) => kinds.push(kind),
            Err(problem) => issues.push(TableIssue { sheet: STOCK_SHEET, row: Some(row), problem }),
        }
    }
    (kinds, issues)
}

/// 🔍️ The stock table's rows that disagree with `document`: new kinds and edited attributes, neither of which an import writes.
fn stock_differences(kinds: &BTreeMap<String, ObjectKind>, table: &[Vec<String>], issues: &mut Vec<TableIssue>) {
    let Some(columns) = Columns::read(table, STOCK_SHEET, &STOCK_COLUMNS, &[OBJECT_ID_COLUMN], issues) else { return };
    for (row, cells) in columns.records() {
        let id = columns.cell(cells, OBJECT_ID_COLUMN);
        let Some(kind) = kinds.get(id) else {
            issues.push(TableIssue { sheet: STOCK_SHEET, row: Some(row), problem: if id.is_empty() { TableProblem::MissingId } else { TableProblem::NewStockObject(id.to_string()) } });
            continue;
        };
        let held: Vec<(&'static str, String)> = described(kind).into_iter().chain(STOCK_COLUMNS[5..].iter().copied().zip(geometry_cells(&kind.geometry))).collect();
        for (column, value) in held {
            let written = columns.cell(cells, column);
            let same = written == value.trim() || written.parse::<f64>().ok().zip(value.parse::<f64>().ok()).is_some_and(|(left, right)| left == right);
            if columns.at.contains_key(column) && !same {
                issues.push(TableIssue { sheet: STOCK_SHEET, row: Some(row), problem: TableProblem::ReadOnly { object_id: id.to_string(), column } });
            }
        }
    }
}

/// 🧭️ The curation decisions that merge `tables` into `document` by object id, with everything left behind reported.
/// Curated kinds the table does not name stay as they are; a count of zero removes its kind.
pub fn plan_import(document: &CurationSnapshot, tables: &CurationTables) -> (Vec<CurationDecision>, Vec<TableIssue>) {
    let kinds = kinds_by_id(document);
    let (rows, read) = read_curated_table(&tables.curated);
    let mut issues = tables.issues.clone();
    issues.extend(read);
    let mut decisions = Vec::new();
    for CuratedRow { row, item, described: written } in rows {
        let mut report = |problem| issues.push(TableIssue { sheet: CURATED_SHEET, row: Some(row), problem });
        let Some(kind) = kinds.get(&item.object_id) else {
            report(TableProblem::UnknownObject(item.object_id));
            continue;
        };
        for (column, value) in described(kind) {
            if written.iter().any(|(name, text)| *name == column && *text != value.trim()) {
                report(TableProblem::ReadOnly { object_id: item.object_id.clone(), column });
            }
        }
        if item.count > kind.availability {
            report(TableProblem::Clamped { object_id: item.object_id.clone(), count: item.count, availability: kind.availability });
        }
        let decision = curation_decision_for_set(document, &item.object_id, item.count);
        if decision != CurationDecision::NoOp {
            decisions.push(decision);
        }
    }
    if let Some(stock) = &tables.stock {
        stock_differences(&kinds, stock, &mut issues);
    }
    (decisions, issues)
}

/// 🏗️ The document a file describes on its own: the stock its stock table rebuilds (none without one) under its curated selection.
pub fn snapshot_of(tables: &CurationTables) -> (CurationSnapshot, Vec<TableIssue>) {
    let (rows, read) = read_curated_table(&tables.curated);
    let (stock, stock_issues) = tables.stock.as_deref().map(read_stock_table).unwrap_or_default();
    let mut issues = tables.issues.clone();
    issues.extend(read);
    issues.extend(stock_issues);
    let curated = rows.into_iter().map(|row| row.item).filter(|item| item.count > 0).collect();
    (crate::curation_snapshot_from_stock(&stock, curated), issues)
}

/// ✂️ The curated table as a delimited text can hold it without quoting: tabs and line breaks become spaces and are reported.
pub fn unquoted_table(mut table: Vec<Vec<String>>) -> (Vec<Vec<String>>, Vec<TableIssue>) {
    let mut issues = Vec::new();
    for (index, row) in table.iter_mut().enumerate().skip(1) {
        let object_id = row.first().cloned().unwrap_or_default().replace(['\t', '\r', '\n'], " ");
        for (column, value) in CURATED_COLUMNS.into_iter().zip(row.iter_mut()) {
            if value.contains(['\t', '\r', '\n']) {
                *value = value.replace(['\t', '\r', '\n'], " ");
                issues.push(TableIssue { sheet: CURATED_SHEET, row: Some(index + 1), problem: TableProblem::ControlCharacter { object_id: object_id.clone(), column } });
            }
        }
    }
    (table, issues)
}

/// 🗃️ The report a delimited export carries for the stock it leaves out.
pub fn catalogue_left_out(document: &CurationSnapshot) -> Option<TableIssue> {
    let count = document.stock_extra.len();
    (count > 0).then_some(TableIssue { sheet: CURATED_SHEET, row: None, problem: TableProblem::CatalogueLeftOut(count) })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
