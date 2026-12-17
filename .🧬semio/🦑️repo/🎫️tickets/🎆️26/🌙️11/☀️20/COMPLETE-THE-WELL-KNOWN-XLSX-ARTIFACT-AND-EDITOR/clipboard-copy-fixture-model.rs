use std::{borrow::Cow, collections::BTreeMap};

#[derive(Clone, Debug)]
enum XlsxCellValue {
    Empty,
    Boolean(bool),
    Number(f64),
    SharedString(usize),
    InlineString(String),
    Error(String),
    Formula { expr: String, cached: Option<Box<XlsxCellValue>> },
}

#[derive(Clone)]
struct Entry { row: u32, col: u32, value: XlsxCellValue }
#[derive(Clone)]
struct Group { first_row: u32, first_col: u32, last_row: u32, last_col: u32 }
struct Range { sheet: usize, top: u32, left: u32, bottom: u32, right: u32 }
impl Range {
    fn contains(&self, row: u32, column: u32) -> bool {
        (self.top..=self.bottom).contains(&row) && (self.left..=self.right).contains(&column)
    }
}
struct XlsxSnapshot { name: String, shared_strings: Vec<String>, cells: Vec<Entry>, groups: Vec<Group> }
impl XlsxSnapshot {
    fn source(&self) -> ((), &Self) { ((), self) }
    fn shared_strings(&self) -> &Vec<String> { &self.shared_strings }
}
trait SharedStringSource {
    fn text(&self, index: usize) -> Option<Cow<'_, str>>;
}
impl SharedStringSource for Vec<String> {
    fn text(&self, index: usize) -> Option<Cow<'_, str>> {
        self.get(index).map(|value| Cow::Borrowed(value.as_str()))
    }
}
#[derive(Clone, Copy)]
enum Locale { En, De }
pub struct FaultOrigin;
#[allow(non_upper_case_globals)]
impl FaultOrigin { const App: u8 = 0; }
mod semio_plugin { pub use super::FaultOrigin; }
#[derive(Debug)]
struct Fault;
impl Fault { fn new(_: u8, _: &str, _: &str) -> Self { Self } }
#[derive(Debug)]
enum ClipboardError { Invalid(String), Refused(Fault) }
#[derive(Debug)]
struct ClipboardFragment { schema: String, media_type: u8, dsl_text: String, pack_bytes: Option<Vec<u8>>, source_app: String, label: String }
const CLIPBOARD_TEXT_MAX_BYTES: usize = 1 << 20;
const SCHEMA: &str = "stdio.xlsx.clipboard.typed-range";
const ARRAY_COPY_RANGE_REQUIRED: &str = "partial";
const ARRAY_COPY_RANGE_REQUIRED_EN: &str = "Copy the whole array";
fn media_type() -> u8 { 1 }
fn invalid(message: impl std::fmt::Display) -> ClipboardError { ClipboardError::Invalid(message.to_string()) }
fn clipboard_rectangle(ids: &[String]) -> Result<Range, ClipboardError> {
    let coordinates: Vec<u32> = ids.iter().map(|value| value.parse::<u32>().unwrap()).collect();
    Ok(Range { sheet: 0, top: coordinates[0], left: coordinates[1], bottom: coordinates[2], right: coordinates[3] })
}
fn project_clipboard_selection<'a>(s: &'a XlsxSnapshot, range: &Range) -> Result<(&'a XlsxSnapshot, Vec<Entry>), ClipboardError> {
    let _sheet = range.sheet;
    Ok((s, s.cells.iter().filter(|cell| range.contains(cell.row, cell.col)).cloned().collect()))
}
fn array_formula_groups(s: &XlsxSnapshot) -> Result<Vec<Group>, &'static str> { Ok(s.groups.clone()) }
fn column_letter(column: u32) -> String { format!("C{column}") }
fn displayed_text(value: &XlsxCellValue, shared: &[String]) -> String {
    match value {
        XlsxCellValue::Empty => String::new(),
        XlsxCellValue::Boolean(value) => value.to_string(),
        XlsxCellValue::Number(value) => value.to_string(),
        XlsxCellValue::SharedString(index) => shared.get(*index).cloned().unwrap_or_default(),
        XlsxCellValue::InlineString(text) | XlsxCellValue::Error(text) => text.clone(),
        XlsxCellValue::Formula { cached, .. } => cached.as_ref().map(|v| displayed_text(v, shared)).unwrap_or_default(),
    }
}
fn render_xlsx_cell_presentation(value: &XlsxCellValue, shared: &Vec<String>, _: Option<()>, locale: Option<Locale>) -> Option<String> {
    let rendered = displayed_text(value, shared);
    if matches!(locale, Some(Locale::De)) && matches!(value, XlsxCellValue::Number(_)) {
        Some(rendered.replace('.', ","))
    } else {
        Some(rendered)
    }
}
