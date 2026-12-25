//! 🧾️ `calculated-columns`: columns of a schedule computed by a formula over its other columns. Formulas are the expressions of `semio_framework_expression` (arithmetic, comparisons, `if`, `min`, `max`,
//! `round`, `+` joining texts); a column is named by the token of its key (`width`, `net_area`, `` `Pset_Wall.FireRating` ``), another calculated column by its name, and `` `text:width` `` is the printed
//! text of a column. Lengths, areas and volumes keep their dimension in SI units; counts, masses, U-values and property numbers are plain numbers. Each row is a parameter set, so a cycle, a type error or a
//! missing value stays in the cells it touches. A total adds the values of the rows it covers and is an error when one of them is; a collapsed row (`itemize = false`) adds the values of its elements.
//!
//! See `🧬️schema/🔣️.json`.

use semio_framework_expression::{evaluate_all, parse, AreaUnit, ErrorKind, ExprError, Expr, Kind, LengthUnit, Value, VolumeUnit};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::ElementQuantity;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::rows::AuthoredView;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::{schedule_of, RowKind, ScheduleCell, ScheduleRow, ScheduleTable};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ScheduleColumn, ScheduleKey};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Schedule;
use std::collections::{BTreeMap, BTreeSet};

/// 🧮️ One calculated column: its name (heading and reference), its formula and whether it is summed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalculatedColumn {
    pub name: String,
    pub formula: String,
    pub total: bool,
}

/// 🚨️ Why one calculated cell has no value: a stable code and the names or message involved.
#[derive(Clone, Debug, PartialEq)]
pub struct CellError {
    pub code: &'static str,
    pub detail: String,
}

impl CellError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self { code, detail: detail.into() }
    }

    /// 🌐️ The message of the error in every language.
    pub fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (en, de) = match self.code {
            "cycle" => ("Circular reference", "Zirkelbezug"),
            "missing-value" => ("A referenced cell is empty", "Eine referenzierte Zelle ist leer"),
            "unknown-parameter" => ("Unknown column", "Unbekannte Spalte"),
            "failed-dependency" => ("A referenced column has an error", "Eine referenzierte Spalte ist fehlerhaft"),
            "operand-kind" | "mixed-kinds" | "branch-kinds" | "exponent" | "declared-kind" => ("Types or units do not match", "Typen oder Einheiten passen nicht zusammen"),
            "division-by-zero" => ("Division by zero", "Division durch null"),
            "domain" => ("Undefined for this value", "Für diesen Wert nicht definiert"),
            "overflow" => ("The result is not a finite number", "Das Ergebnis ist keine endliche Zahl"),
            "duplicate-name" => ("The column name is empty or already used", "Der Spaltenname ist leer oder bereits vergeben"),
            "total-of-errors" => ("Rows with errors cannot be summed", "Zeilen mit Fehlern können nicht summiert werden"),
            "unknown-function" | "argument-count" | "arity" => ("Unknown function or wrong number of arguments", "Unbekannte Funktion oder falsche Anzahl von Argumenten"),
            "unknown-unit" => ("Unknown unit", "Unbekannte Einheit"),
            _ => ("The formula is not valid", "Die Formel ist ungültig"),
        };
        semio_ui_locale::LocalizedLabel::native(en, de)
    }
}

/// 🔲️ The content of one calculated cell.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum CalculatedCell {
    #[default]
    Empty,
    Value(Value),
    Error(CellError),
}

impl CalculatedCell {
    /// 🧾️ The plain schedule cell: the SI magnitude or the text; empty for an empty or failed cell.
    pub fn schedule_cell(&self) -> ScheduleCell {
        match self {
            Self::Value(Value::Text(text)) => ScheduleCell::text(text.clone()),
            Self::Value(Value::Bool(flag)) => ScheduleCell::text(flag.to_string()),
            Self::Value(value) => value.magnitude().map_or(ScheduleCell::Empty, ScheduleCell::number),
            Self::Empty | Self::Error(_) => ScheduleCell::Empty,
        }
    }

    /// 📏️ The unit symbol of the value, empty for plain numbers and texts.
    pub fn unit(&self) -> &'static str {
        match self {
            Self::Value(Value::Length(_)) => "m",
            Self::Value(Value::Angle(_)) => "rad",
            Self::Value(Value::Area(_)) => "m²",
            Self::Value(Value::Volume(_)) => "m³",
            _ => "",
        }
    }
}

/// 📋️ A schedule table with its calculated cells: `cells[row][column]` belongs to `table.rows[row]` and `names[column]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalculatedTable {
    pub table: ScheduleTable,
    pub names: Vec<String>,
    pub cells: Vec<Vec<CalculatedCell>>,
}

//#region 🔖️Row
fn kind_of(key: &ScheduleKey) -> Kind {
    let unit = match key {
        ScheduleKey::Field { field } => field.unit(),
        ScheduleKey::Property { .. } => "",
    };
    match unit {
        "m" => Kind::Length,
        "m²" => Kind::Area,
        "m³" => Kind::Volume,
        _ => Kind::Number,
    }
}

fn literal(cell: &ScheduleCell, kind: Kind) -> Option<Expr> {
    match cell {
        ScheduleCell::Empty => None,
        ScheduleCell::Text { value } => Some(Expr::Text(value.clone())),
        ScheduleCell::Number { value } => Some(match kind {
            Kind::Length => Expr::Length(*value, LengthUnit::Metre),
            Kind::Area => Expr::Area(*value, AreaUnit::SquareMetre),
            Kind::Volume => Expr::Volume(*value, VolumeUnit::CubicMetre),
            _ => Expr::Number(*value),
        }),
    }
}

struct Formulas {
    parsed: BTreeMap<String, Expr>,
    refused: Vec<Option<CellError>>,
}

fn formulas(tokens: &[String], columns: &[CalculatedColumn]) -> Formulas {
    let mut parsed = BTreeMap::new();
    let mut taken: BTreeSet<&str> = tokens.iter().map(String::as_str).collect();
    let refused = columns
        .iter()
        .map(|column| {
            if column.name.trim().is_empty() || column.name.starts_with("text:") || !taken.insert(column.name.as_str()) {
                return Some(CellError::new("duplicate-name", column.name.clone()));
            }
            match parse(&column.formula) {
                Ok(expr) => {
                    parsed.insert(column.name.clone(), expr);
                    None
                }
                Err(error) => Some(CellError::new(error.code(), column.formula.clone())),
            }
        })
        .collect();
    Formulas { parsed, refused }
}

fn cell_error(error: &ExprError, missing: &BTreeSet<&str>, columns: &[CalculatedColumn]) -> CellError {
    match &error.kind {
        ErrorKind::UnknownParam { name } if missing.contains(name.as_str()) => CellError::new("missing-value", name.clone()),
        ErrorKind::UnknownParam { name } if columns.iter().any(|column| column.name == *name) => CellError::new("failed-dependency", name.clone()),
        ErrorKind::UnknownParam { name } | ErrorKind::FailedDependency { name } => CellError::new(error.code(), name.clone()),
        ErrorKind::Cycle { members } => CellError::new(error.code(), members.join(", ")),
        kind => CellError::new(error.code(), kind.message()),
    }
}

fn row_cells(tokens: &[String], kinds: &[Kind], cells: &[ScheduleCell], formulas: &Formulas, columns: &[CalculatedColumn]) -> Vec<CalculatedCell> {
    let mut params = formulas.parsed.clone();
    let mut missing: BTreeSet<&str> = BTreeSet::new();
    for ((token, kind), cell) in tokens.iter().zip(kinds).zip(cells) {
        params.insert(format!("text:{token}"), Expr::Text(cell.printed()));
        match literal(cell, *kind) {
            Some(expr) => {
                params.insert(token.clone(), expr);
            }
            None => {
                missing.insert(token.as_str());
            }
        }
    }
    let resolved = evaluate_all(&params, &BTreeMap::new());
    columns
        .iter()
        .zip(&formulas.refused)
        .map(|(column, refused)| match refused {
            Some(error) => CalculatedCell::Error(error.clone()),
            None => match resolved.values.get(&column.name) {
                Some(value) => CalculatedCell::Value(value.clone()),
                None => resolved.errors.get(&column.name).map_or(CalculatedCell::Empty, |error| CalculatedCell::Error(cell_error(error, &missing, columns))),
            },
        })
        .collect()
}
//#endregion 🔖️Row

//#region 🔖️Totals
/// ➕️ The sum of calculated cells: empty cells are skipped, one failed cell fails the sum, and only numbers of one unit add up.
pub fn total_of<'a>(cells: impl IntoIterator<Item = &'a CalculatedCell>) -> CalculatedCell {
    let mut sum: Option<(Kind, f64)> = None;
    for cell in cells {
        let value = match cell {
            CalculatedCell::Empty => continue,
            CalculatedCell::Error(error) => return CalculatedCell::Error(CellError::new("total-of-errors", error.code)),
            CalculatedCell::Value(value) => value,
        };
        let Some(magnitude) = value.magnitude() else { return CalculatedCell::Error(CellError::new("operand-kind", value.kind().name())) };
        sum = match sum {
            None => Some((value.kind(), magnitude)),
            Some((kind, so_far)) if kind == value.kind() => Some((kind, so_far + magnitude)),
            Some(_) => return CalculatedCell::Error(CellError::new("mixed-kinds", value.kind().name())),
        };
    }
    match sum {
        None => CalculatedCell::Empty,
        Some((kind, magnitude)) => Value::of_kind(kind, magnitude).filter(|_| magnitude.is_finite()).map_or_else(|| CalculatedCell::Error(CellError::new("overflow", kind.name())), CalculatedCell::Value),
    }
}

fn summary(part: &[&Vec<CalculatedCell>], columns: &[CalculatedColumn], fill: bool) -> Vec<CalculatedCell> {
    columns
        .iter()
        .enumerate()
        .map(|(index, column)| match part.first() {
            Some(_) if column.total => total_of(part.iter().map(|row| &row[index])),
            Some(first) if fill && part.iter().all(|row| row[index] == first[index]) => first[index].clone(),
            _ => CalculatedCell::Empty,
        })
        .collect()
}
//#endregion 🔖️Totals

//#region 🔖️Table
/// 🧮️ The calculated cells of `table`. `items` holds the rows the formulas run on: `table` itself when the schedule lists every element (`collapsed` is `None`), otherwise the itemized table of the same
/// scope, sort and grouping whose columns `collapsed` indexes to partition it the way the rows of `table` were collapsed. A grand total row is appended when only calculated columns are summed.
pub fn calculate(mut table: ScheduleTable, items: &ScheduleTable, collapsed: Option<&[usize]>, columns: &[CalculatedColumn]) -> CalculatedTable {
    let tokens: Vec<String> = items.keys.iter().map(ScheduleKey::token).collect();
    let kinds: Vec<Kind> = items.keys.iter().map(kind_of).collect();
    let formulas = formulas(&tokens, columns);
    let lines: Vec<&ScheduleRow> = items.rows.iter().filter(|row| row.kind == RowKind::Item).collect();
    let values: Vec<Vec<CalculatedCell>> = lines.iter().map(|row| row_cells(&tokens, &kinds, &row.cells, &formulas, columns)).collect();
    let mut parts: Vec<(&ScheduleRow, Vec<&Vec<CalculatedCell>>)> = Vec::new();
    if let Some(keys) = collapsed {
        for (line, value) in lines.iter().copied().zip(&values) {
            match parts.iter_mut().find(|(first, _)| keys.iter().all(|key| first.cells[*key] == line.cells[*key])) {
                Some((_, part)) => part.push(value),
                None => parts.push((line, vec![value])),
            }
        }
    }
    if !table.rows.is_empty() && columns.iter().any(|column| column.total) && !table.rows.iter().any(|row| row.kind == RowKind::Total) {
        table.rows.push(ScheduleRow { kind: RowKind::Total, level: 0, elements: Vec::new(), cells: vec![ScheduleCell::Empty; table.keys.len()] });
    }
    let all: Vec<&Vec<CalculatedCell>> = values.iter().collect();
    let mut item = 0;
    let mut group = 0;
    let mut closed: Vec<(u32, usize)> = Vec::new();
    let cells = table
        .rows
        .iter()
        .map(|row| match row.kind {
            RowKind::Item => {
                item += 1;
                values[item - 1].clone()
            }
            RowKind::Total => summary(&all, columns, false),
            RowKind::Group if collapsed.is_some() => {
                group += 1;
                parts.get(group - 1).map_or_else(|| summary(&[], columns, false), |(_, part)| summary(part, columns, true))
            }
            RowKind::Group => {
                let begin = closed.iter().rev().find(|(level, _)| *level <= row.level).map_or(0, |(_, position)| *position);
                closed.push((row.level, item));
                summary(&all[begin..item], columns, false)
            }
        })
        .collect();
    CalculatedTable { table, names: columns.iter().map(|column| column.name.clone()).collect(), cells }
}

/// 📋️ The table of `schedule` with the calculated columns `columns`.
pub fn calculated_schedule(schedule: &Schedule, view: &AuthoredView, quantities: &BTreeMap<&str, &ElementQuantity>, columns: &[CalculatedColumn]) -> CalculatedTable {
    let table = schedule_of(schedule, view, quantities);
    if schedule.itemize {
        let items = table.clone();
        return calculate(table, &items, None, columns);
    }
    let mut wide = schedule.clone();
    wide.itemize = true;
    for group in &schedule.group {
        if !wide.columns.iter().any(|column| column.key == group.key) {
            wide.columns.push(ScheduleColumn { key: group.key.clone(), heading: None, total: false });
        }
    }
    let keys: Vec<usize> = if schedule.group.is_empty() {
        schedule.columns.iter().enumerate().filter(|(_, column)| !column.total).map(|(index, _)| index).collect()
    } else {
        schedule.group.iter().filter_map(|group| wide.columns.iter().position(|column| column.key == group.key)).collect()
    };
    let items = schedule_of(&wide, view, quantities);
    calculate(table, &items, Some(&keys), columns)
}
//#endregion 🔖️Table
