//! 📊️ Room and area schedule: one row per program element, against the semio `table` hub.

use super::{blank_element, dropped_parts, parse_word, refused, warning, word};
use crate::standards::v1::subsets::any::schema::kernel::{EntityId, QuantitySpec};
use crate::standards::v1::subsets::any::schema::registers::{ProgramElement, ProgramElementKind};
use crate::standards::v1::subsets::any::schema::snapshot::{empty_plugin, ProgramSnapshot};
use semio_framework::io_schema::{IoOutcome, IoResult};
use semio_framework_diagnostic::Diagnostic;
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot, STDIO_SEMIOTABLE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

const TEXT_COLUMNS: [&str; 6] = ["id", "code", "name", "kind", "parent_id", "level"];

type Number = fn(&mut QuantitySpec) -> &mut Option<f64>;
type Measure = fn(&mut ProgramElement) -> &mut QuantitySpec;

const MEASURES: [(&str, Measure); 4] = [("area", |element| &mut element.area), ("volume", |element| &mut element.volume), ("height", |element| &mut element.height), ("occupancy", |element| &mut element.occupancy)];
const BANDS: [(&str, Number); 7] = [
    ("min", |quantity| &mut quantity.min),
    ("target", |quantity| &mut quantity.target),
    ("max", |quantity| &mut quantity.max),
    ("current", |quantity| &mut quantity.current),
    ("forecast", |quantity| &mut quantity.forecast),
    ("peak", |quantity| &mut quantity.peak),
    ("average", |quantity| &mut quantity.average),
];

fn number_columns() -> Vec<String> {
    MEASURES.iter().flat_map(|(measure, _)| BANDS.iter().map(move |(band, _)| format!("{measure}_{band}")).chain([format!("{measure}_unit")])).collect()
}

fn text_cell(text: &str) -> SemioValue {
    if text.is_empty() {
        SemioValue::Null
    } else {
        SemioValue::Str { value: text.to_string() }
    }
}

/// 📤️ The schedule of every program element.
pub fn export(program: &ProgramSnapshot) -> (SemioTableSnapshot, Vec<Diagnostic>) {
    let columns = TEXT_COLUMNS
        .iter()
        .map(|name| SemioTableColumn { name: (*name).to_string(), kind: SemioTableCellKind::Str })
        .chain(number_columns().into_iter().map(|name| SemioTableColumn { kind: if name.ends_with("_unit") { SemioTableCellKind::Str } else { SemioTableCellKind::Float }, name }))
        .collect();
    let mut reduced = 0usize;
    let rows = program
        .elements
        .iter()
        .map(|element| {
            let mut source = element.clone();
            let mut cells = vec![
                text_cell(&source.header.id.0),
                text_cell(&source.code),
                text_cell(&source.header.name),
                text_cell(&word(&source.kind)),
                source.parent_id.as_ref().map_or(SemioValue::Null, |id| text_cell(&id.0)),
                source.level.as_deref().map_or(SemioValue::Null, text_cell),
            ];
            for (_, measure) in MEASURES {
                let quantity = measure(&mut source);
                cells.extend(BANDS.iter().map(|(_, band)| band(quantity).map_or(SemioValue::Null, |number| SemioValue::Float { lexeme: number.to_string() })));
                cells.push(text_cell(&quantity.unit));
            }
            let mut carried = blank_element(&source.header.id.0, &source.header.name, source.kind.clone());
            carried.code.clone_from(&source.code);
            carried.parent_id.clone_from(&source.parent_id);
            carried.level.clone_from(&source.level);
            carried.area = source.area.clone();
            carried.volume = source.volume.clone();
            carried.height = source.height.clone();
            carried.occupancy = source.occupancy.clone();
            reduced += usize::from(carried != *element);
            SemioTableRow { cells }
        })
        .collect();
    let mut diagnostics = dropped_parts(program, &["elements"], "architect.program.table.part-dropped");
    if reduced > 0 {
        diagnostics.push(warning("architect.program.table.element-fields-dropped", format!("{reduced} elements hold fields the schedule does not carry")));
    }
    (SemioTableSnapshot { schema: STDIO_SEMIOTABLE_DOCUMENT_SCHEMA.into(), columns, rows }, diagnostics)
}

/// 📥️ A new program holding one element per row; columns are matched by name and `name` is required.
pub fn import(table: &SemioTableSnapshot) -> IoResult<ProgramSnapshot> {
    let numbers = number_columns();
    let mut diagnostics = Vec::new();
    for column in &table.columns {
        if !TEXT_COLUMNS.contains(&column.name.as_str()) && !numbers.contains(&column.name) {
            diagnostics.push(warning("architect.program.table.column-ignored", format!("column {} is not part of the room schedule", column.name)));
        }
    }
    let index = |name: &str| table.columns.iter().position(|column| column.name == name);
    if index("name").is_none() {
        return Err(refused("a room schedule needs a `name` column"));
    }
    let mut program = empty_plugin();
    let (mut unnamed_kinds, mut unitless) = (0usize, 0usize);
    for (row_index, row) in table.rows.iter().enumerate() {
        let cell = |name: &str| index(name).and_then(|at| row.cells.get(at)).filter(|value| !matches!(value, SemioValue::Null));
        let text = |name: &str| match cell(name) {
            None => Ok(None),
            Some(SemioValue::Str { value }) => Ok(Some(value.clone()).filter(|value| !value.is_empty())),
            Some(_) => Err(refused(format!("row {}: column {name} must hold text", row_index + 1))),
        };
        let number = |name: &str| match cell(name) {
            None => Ok(None),
            Some(SemioValue::Float { lexeme } | SemioValue::Int { lexeme }) => lexeme.parse::<f64>().map(Some).map_err(|_| refused(format!("row {}: column {name} holds no number: {lexeme}", row_index + 1))),
            Some(SemioValue::Str { value }) if value.trim().is_empty() => Ok(None),
            Some(SemioValue::Str { value }) => value.trim().parse::<f64>().map(Some).map_err(|_| refused(format!("row {}: column {name} holds no number: {value}", row_index + 1))),
            Some(_) => Err(refused(format!("row {}: column {name} must hold a number", row_index + 1))),
        };
        let name = text("name")?.ok_or_else(|| refused(format!("row {}: empty name", row_index + 1)))?;
        let kind = match text("kind")? {
            Some(kind) => parse_word::<ProgramElementKind>(&kind).ok_or_else(|| refused(format!("row {}: unknown kind {kind}", row_index + 1)))?,
            None => {
                unnamed_kinds += 1;
                ProgramElementKind::Other
            }
        };
        let id = text("id")?.unwrap_or_else(|| format!("element-row-{}", row_index + 1));
        if program.elements.iter().any(|element| element.header.id.0 == id) {
            return Err(refused(format!("row {}: duplicate id {id}", row_index + 1)));
        }
        let mut element = blank_element(&id, &name, kind);
        element.code = text("code")?.unwrap_or_default();
        element.parent_id = text("parent_id")?.map(EntityId);
        element.level = text("level")?;
        for (measure_name, measure) in MEASURES {
            let quantity = measure(&mut element);
            for (band_name, band) in BANDS {
                *band(quantity) = number(&format!("{measure_name}_{band_name}"))?;
            }
            quantity.unit = text(&format!("{measure_name}_unit"))?.unwrap_or_default();
            if quantity.unit.is_empty() && BANDS.iter().any(|(_, band)| band(quantity).is_some()) {
                unitless += 1;
            }
        }
        program.elements.push(element);
    }
    if unnamed_kinds > 0 {
        diagnostics.push(warning("architect.program.table.kind-missing", format!("{unnamed_kinds} rows name no kind and are imported as `other`")));
    }
    if unitless > 0 {
        diagnostics.push(warning("architect.program.table.unit-missing", format!("{unitless} quantities have numbers but no unit; none was assumed")));
    }
    diagnostics.push(warning("architect.program.table.registers-missing", "a room schedule names rooms only; project data and every other register stay empty"));
    Ok(IoOutcome { value: program, diagnostics })
}
