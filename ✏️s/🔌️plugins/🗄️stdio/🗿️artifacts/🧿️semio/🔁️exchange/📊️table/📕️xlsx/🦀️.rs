//! 📕️ Tables as a SpreadsheetML workbook: one sheet per table, header row first, typed cells and date styles.

use crate::{Cell, Date, ExchangeError, LossKind, Losses, Table};
use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxSnapshot, XlsxWorkbook, XlsxXmlPart};
use semio_s_artifact_stdio_xlsx_base_number_format::prepare_number_formats;
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};
use std::collections::{BTreeMap, HashMap, HashSet};

const STYLES_PART: &str = "xl/styles.xml";
const STYLES_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml";
const STYLES_RELATIONSHIP: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles";
const SPREADSHEET_NAMESPACE: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const DATE_STYLE: usize = 1;
const DATE_TIME_STYLE: usize = 2;
const MAX_EXACT_INTEGER: u64 = 1 << 53;

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

/// 🔢️ The 1900-system serial of a date, from 1900-03-01 on.
pub fn serial_of(date: Date) -> Option<f64> {
    let days = days_from_civil(i64::from(date.year), i64::from(date.month), i64::from(date.day)) - days_from_civil(1899, 12, 30);
    if days < 61 || date.year > 9999 {
        return None;
    }
    let seconds = date.time.map_or(0, |(hour, minute, second)| i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second));
    Some(days as f64 + seconds as f64 / 86_400.0)
}

fn date_of(serial: f64, date_1904: bool, with_time: bool) -> Option<Date> {
    if !(0.0..2_958_466.0).contains(&serial) {
        return None;
    }
    let total = (serial * 86_400.0).round() as i64;
    let mut days = total.div_euclid(86_400);
    let seconds = total.rem_euclid(86_400);
    let epoch = if date_1904 {
        days_from_civil(1904, 1, 1)
    } else {
        if days < 61 {
            days += 1;
        }
        days_from_civil(1899, 12, 30)
    };
    let (year, month, day) = civil_from_days(epoch + days);
    let time = (with_time || seconds != 0).then(|| ((seconds / 3600) as u8, (seconds / 60 % 60) as u8, (seconds % 60) as u8));
    Some(Date { year: i32::try_from(year).ok()?, month: month as u8, day: day as u8, time })
}

fn sheet_names(tables: &[Table], losses: &mut Losses) -> Vec<String> {
    let mut taken = HashSet::new();
    tables.iter().enumerate().map(|(index, table)| {
        let cleaned: String = table.name.chars().map(|character| if "[]:*?/\\".contains(character) || character.is_control() { '_' } else { character }).collect();
        let cleaned = cleaned.trim_matches('\'').trim();
        let base: String = if cleaned.is_empty() { format!("Sheet{}", index + 1) } else { cleaned.chars().take(31).collect() };
        let mut name = base.clone();
        let mut suffix = 2;
        while !taken.insert(name.to_lowercase()) {
            let tail = format!(" ({suffix})");
            name = base.chars().take(31 - tail.len()).collect::<String>() + &tail;
            suffix += 1;
        }
        if name != table.name && !table.name.is_empty() {
            losses.add(LossKind::SheetNameChanged, &table.name);
        }
        name
    }).collect()
}

fn cell_value(cell: &Cell, place: &str, style: &mut Option<usize>, losses: &mut Losses) -> XlsxCellValue {
    match cell {
        Cell::Empty => XlsxCellValue::Empty,
        Cell::Text(text) => XlsxCellValue::InlineString(text.clone()),
        Cell::Integer(value) if value.unsigned_abs() <= MAX_EXACT_INTEGER => XlsxCellValue::Number(*value as f64),
        Cell::Integer(value) => {
            losses.add(LossKind::NumberWrittenAsText, place);
            XlsxCellValue::InlineString(value.to_string())
        }
        Cell::Number(value) if value.is_finite() => XlsxCellValue::Number(*value),
        Cell::Number(value) => {
            losses.add(LossKind::NumberWrittenAsText, place);
            XlsxCellValue::InlineString(value.to_string())
        }
        Cell::Bool(value) => XlsxCellValue::Boolean(*value),
        Cell::Date(date) => match serial_of(*date) {
            Some(serial) => {
                *style = Some(if date.time.is_some() { DATE_TIME_STYLE } else { DATE_STYLE });
                XlsxCellValue::Number(serial)
            }
            None => {
                losses.add(LossKind::DateWrittenAsText, place);
                XlsxCellValue::InlineString(date.iso())
            }
        },
        Cell::Formula { expression, cached } => XlsxCellValue::Formula {
            expr: expression.strip_prefix('=').unwrap_or(expression).to_string(),
            cached: cached.as_deref().filter(|cached| !matches!(cached, Cell::Empty | Cell::Formula { .. })).map(|cached| Box::new(cell_value(cached, place, style, losses))),
        },
    }
}

fn element(name: &str, attributes: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attributes.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}

fn styles_document() -> XmlDocument {
    let number_format = |id: &str, code: &str| element("numFmt", &[("numFmtId", id), ("formatCode", code)], Vec::new());
    let format = |id: &str, apply: &str| element("xf", &[("numFmtId", id), ("fontId", "0"), ("fillId", "0"), ("borderId", "0"), ("xfId", "0"), ("applyNumberFormat", apply)], Vec::new());
    let fill = |pattern: &str| element("fill", &[], vec![element("patternFill", &[("patternType", pattern)], Vec::new())]);
    let root = element("styleSheet", &[("xmlns", SPREADSHEET_NAMESPACE)], vec![
        element("numFmts", &[("count", "2")], vec![number_format("164", "yyyy-mm-dd"), number_format("165", "yyyy-mm-dd hh:mm:ss")]),
        element("fonts", &[("count", "1")], vec![element("font", &[], vec![element("sz", &[("val", "11")], Vec::new()), element("name", &[("val", "Calibri")], Vec::new())])]),
        element("fills", &[("count", "2")], vec![fill("none"), fill("gray125")]),
        element("borders", &[("count", "1")], vec![element("border", &[], Vec::new())]),
        element("cellStyleXfs", &[("count", "1")], vec![element("xf", &[("numFmtId", "0"), ("fontId", "0"), ("fillId", "0"), ("borderId", "0")], Vec::new())]),
        element("cellXfs", &[("count", "3")], vec![format("0", "0"), format("164", "1"), format("165", "1")]),
        element("cellStyles", &[("count", "1")], vec![element("cellStyle", &[("name", "Normal"), ("xfId", "0"), ("builtinId", "0")], Vec::new())]),
    ]);
    XmlDocument { root: Some(root), doctype: None, declaration: None, prolog: Vec::new(), epilog: Vec::new() }
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn address(reference: &str) -> Option<(u32, u32)> {
    let split = reference.find(|character: char| character.is_ascii_digit())?;
    let (letters, digits) = reference.split_at(split);
    let column = letters.bytes().try_fold(0u32, |column, byte| byte.is_ascii_uppercase().then(|| column.checked_mul(26)?.checked_add(u32::from(byte - b'A') + 1)).flatten())?;
    Some((digits.parse().ok()?, column.checked_sub(1)?))
}

/// 🔎️ Visits every cell element of a worksheet with its `(row, column)`.
fn for_each_cell(document: &mut XmlDocument, visit: &mut impl FnMut((u32, u32), &mut Vec<XmlAttr>)) {
    let Some(XmlNode::Element { children, .. }) = document.root.as_mut() else { return };
    for data in children.iter_mut() {
        let XmlNode::Element { name, children: rows, .. } = data else { continue };
        if local(name) != "sheetData" {
            continue;
        }
        for row in rows {
            let XmlNode::Element { children: cells, .. } = row else { continue };
            for cell in cells {
                let XmlNode::Element { attrs, .. } = cell else { continue };
                if let Some(at) = attrs.iter().find(|attribute| attribute.name == "r").and_then(|attribute| address(&attribute.value)) {
                    visit(at, attrs);
                }
            }
        }
    }
}

fn add_styles(snapshot: &mut XlsxSnapshot, styled: &[HashMap<(u32, u32), usize>]) -> Result<(), ExchangeError> {
    let workbook = snapshot.workbook_part_path().ok_or_else(|| ExchangeError::new("workbook part missing"))?;
    let worksheets = snapshot.worksheet_part_paths();
    for (path, styles) in worksheets.iter().zip(styled) {
        let part = snapshot.xml_part_mut(path).ok_or_else(|| ExchangeError::new("worksheet part missing"))?;
        for_each_cell(&mut part.document, &mut |at, attributes| {
            if let Some(style) = styles.get(&at) {
                attributes.push(XmlAttr { name: "s".into(), value: style.to_string() });
            }
        });
    }
    snapshot.opc.add_generated_relationship(&workbook, STYLES_RELATIONSHIP, "styles.xml");
    snapshot.opc.content_types.set_override(STYLES_PART, STYLES_CONTENT_TYPE);
    snapshot.xml_parts.push(XlsxXmlPart { path: STYLES_PART.into(), content_type: STYLES_CONTENT_TYPE.into(), document: styles_document() });
    snapshot.xml_parts.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(())
}

/// 📤️ The workbook snapshot of the tables; an empty list yields one empty sheet.
pub fn workbook(tables: &[Table], losses: &mut Losses) -> Result<XlsxSnapshot, ExchangeError> {
    let empty = [Table::default()];
    let tables = if tables.is_empty() { &empty[..] } else { tables };
    let mut sheets = Vec::new();
    let mut styled = Vec::new();
    for (table, name) in tables.iter().zip(sheet_names(tables, losses)) {
        let mut cells: Vec<XlsxCell> = table.columns.iter().enumerate().map(|(column, header)| XlsxCell { row: 1, col: column as u32, value: XlsxCellValue::InlineString(header.clone()) }).collect();
        let mut styles = HashMap::new();
        for (index, row) in table.rows.iter().enumerate() {
            let number = u32::try_from(index + 2).map_err(|_| ExchangeError::new("too many rows"))?;
            let before = cells.len();
            for (column, cell) in row.iter().enumerate() {
                let mut style = None;
                let value = cell_value(cell, &table.name, &mut style, losses);
                if value == XlsxCellValue::Empty {
                    continue;
                }
                if let Some(style) = style {
                    styles.insert((number, column as u32), style);
                }
                cells.push(XlsxCell { row: number, col: column as u32, value });
            }
            if cells.len() == before {
                cells.push(XlsxCell { row: number, col: 0, value: XlsxCellValue::Empty });
            }
        }
        sheets.push(XlsxSheet { name, cells });
        styled.push(styles);
    }
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: Vec::new() });
    add_styles(&mut snapshot, &styled)?;
    Ok(snapshot)
}

pub(crate) fn write(tables: &[Table], losses: &mut Losses) -> Result<Vec<u8>, ExchangeError> {
    encode_xlsx(&workbook(tables, losses)?).map_err(|error| ExchangeError::new(format!("{error:?}")))
}

/// 📅️ Whether a number format shows a calendar date, and whether it also shows a time.
fn date_format(id: u32, code: Option<&str>) -> Option<bool> {
    match id {
        14..=17 | 27..=36 | 50..=58 => return Some(false),
        22 => return Some(true),
        _ => {}
    }
    let mut plain = String::new();
    let mut characters = code?.chars();
    while let Some(character) = characters.next() {
        match character {
            '"' => {
                characters.find(|next| *next == '"');
            }
            '[' => {
                characters.find(|next| *next == ']');
            }
            '\\' | '_' | '*' => {
                characters.next();
            }
            ';' => break,
            _ => plain.push(character.to_ascii_lowercase()),
        }
    }
    (plain != "general" && plain.contains(['y', 'd'])).then(|| plain.contains(['h', 's']))
}

fn read_value(value: &XlsxCellValue, shared: &[String], date: Option<bool>, date_1904: bool, place: &str, losses: &mut Losses) -> Cell {
    match value {
        XlsxCellValue::Empty => Cell::Empty,
        XlsxCellValue::Number(number) => {
            if let Some(date) = date.and_then(|with_time| date_of(*number, date_1904, with_time)) {
                Cell::Date(date)
            } else if number.fract() == 0.0 && number.abs() <= MAX_EXACT_INTEGER as f64 {
                Cell::Integer(*number as i64)
            } else {
                Cell::Number(*number)
            }
        }
        XlsxCellValue::SharedString(index) => Cell::Text(shared.get(*index).cloned().unwrap_or_default()),
        XlsxCellValue::InlineString(text) => Cell::Text(text.clone()),
        XlsxCellValue::IsoDate(text) => match Date::parse(text).filter(|date| date.iso() == *text) {
            Some(date) => Cell::Date(date),
            None => { losses.add(LossKind::DateReadAsText, place); Cell::Text(text.clone()) }
        },
        XlsxCellValue::Boolean(value) => Cell::Bool(*value),
        XlsxCellValue::Error(error) => {
            losses.add(LossKind::ErrorValueKeptAsText, place);
            Cell::Text(error.clone())
        }
        XlsxCellValue::Formula { expr, cached } => Cell::Formula {
            expression: expr.clone(),
            cached: cached.as_deref().map(|cached| Box::new(read_value(cached, shared, date, date_1904, place, losses))),
        },
    }
}

/// 📥️ The tables of a workbook snapshot, one per sheet.
pub fn tables(snapshot: &XlsxSnapshot, losses: &mut Losses) -> Result<Vec<Table>, ExchangeError> {
    let workbook = snapshot.project_workbook().map_err(|error| ExchangeError::new(format!("{error:?}")))?;
    let formats = prepare_number_formats(snapshot).map_err(ExchangeError::new)?;
    let worksheets = snapshot.worksheet_part_paths();
    let mut result = Vec::new();
    for (index, sheet) in workbook.sheets.iter().enumerate() {
        let mut styles = HashMap::new();
        if let Some(mut document) = worksheets.get(index).and_then(|path| snapshot.xml_part(path)).map(|part| part.document.clone()) {
            for_each_cell(&mut document, &mut |at, attributes| {
                if let Some(style) = attributes.iter().find(|attribute| attribute.name == "s").and_then(|attribute| attribute.value.parse::<usize>().ok()) {
                    styles.insert(at, style);
                }
            });
        }
        let mut rows: BTreeMap<u32, BTreeMap<u32, Cell>> = BTreeMap::new();
        for cell in &sheet.cells {
            let date = styles.get(&(cell.row, cell.col)).and_then(|style| formats.get(*style).ok()).and_then(|format| date_format(format.format_id, format.format_code.as_deref()));
            let value = read_value(&cell.value, &workbook.shared_strings, date, workbook.date_1904, &sheet.name, losses);
            rows.entry(cell.row).or_default().insert(cell.col, value);
        }
        let width = rows.values().filter_map(|row| row.iter().filter(|(_, cell)| **cell != Cell::Empty).map(|(column, _)| *column as usize + 1).max()).max().unwrap_or(0);
        let line = |number: u32| -> Vec<Cell> { (0..width as u32).map(|column| rows.get(&number).and_then(|row| row.get(&column)).cloned().unwrap_or_default()).collect() };
        let last = rows.keys().next_back().copied().unwrap_or(0);
        if width == 0 {
            result.push(Table { name: sheet.name.clone(), ..Table::default() });
            continue;
        }
        result.push(Table { name: sheet.name.clone(), columns: line(1).iter().map(Cell::text).collect(), rows: (2..=last).map(line).collect() });
    }
    Ok(result)
}

pub(crate) fn read(bytes: &[u8], losses: &mut Losses) -> Result<Vec<Table>, ExchangeError> {
    let snapshot = decode_xlsx(bytes).map_err(|error| ExchangeError::new(format!("not a readable workbook: {error:?}")))?;
    tables(&snapshot, losses)
}
