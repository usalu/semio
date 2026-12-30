from io import BytesIO, StringIO
from pathlib import Path
import csv
import json
import subprocess
import tempfile

from openpyxl import Workbook, load_workbook

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor")
clipboard = base / "📋️clipboard"
fixture = json.loads((clipboard / "🧪️tests/🧫️fixtures/localized-copy.json").read_text())
copy_source = (clipboard / "🦀️.rs").read_text()
editor = (base / "🦀️.rs").read_text()

def section(source, start, end):
    return source[source.index(start):source.index(end, source.index(start))]

existing = "\n".join((
    section(editor, "pub(crate) fn xlsx_decimal_separator", "/// 🌐️ Rewrites one typed"),
    section(copy_source, "fn append_tab_separated_field", "fn project_clipboard_selection"),
    section(copy_source, "fn decode_text_rows", "fn decode("),
))
new = section(copy_source, "fn clipboard_text", "fn append_tab_separated_field")
previous = """
fn clipboard_text(value: &XlsxCellValue, shared: &[String], _: Option<Locale>) -> String {
    render_xlsx_cell_presentation(value, shared, None, None).unwrap_or_default()
}
"""
harness = """
#[derive(Clone, Copy, PartialEq)]
pub enum Locale { De, En }
#[derive(Debug, PartialEq)]
pub enum XlsxCellValue {
    Empty, InlineString(String), Number(f64), Boolean(bool), SharedString(usize), Error(String),
    Formula { expr: String, cached: Option<Box<XlsxCellValue>> },
}
mod number_format {
    use super::{Locale, XlsxCellValue};
    pub struct XlsxCellNumberFormat;
    pub fn format_standard_number(_: f64, _: &XlsxCellNumberFormat, _: Locale) -> Option<String> { None }
    pub fn render_xlsx_cell_value(_: &XlsxCellValue, _: &[String], _: Option<Locale>) -> String { unreachable!() }
    pub fn parse_xlsx_cell_value(text: &str, _: Option<Locale>) -> XlsxCellValue {
        XlsxCellValue::Formula { expr: text[1..].into(), cached: None }
    }
}
type ClipboardError = String;
fn invalid(message: &str) -> String { message.into() }
const CLIPBOARD_TEXT_MAX_BYTES: usize = 1_048_576;
"""
harness += next(line for line in copy_source.splitlines() if line.startswith("pub const MAX_CELLS:")) + "\n"

def to_rust(value):
    return json.dumps(value, ensure_ascii=False)

def rust_value(value):
    if isinstance(value, bool):
        return f"XlsxCellValue::Boolean({str(value).lower()})"
    if isinstance(value, (float, int)):
        return f"XlsxCellValue::Number({float(value)})"
    return f"XlsxCellValue::InlineString({to_rust(value)}.into())"

def source_cell(cell):
    kind, *args = cell
    if kind == "shared":
        return "XlsxCellValue::SharedString(0)"
    if kind == "formula":
        return f"XlsxCellValue::Formula {{ expr: {to_rust(args[0])}.into(), cached: Some(Box::new({rust_value(args[1])})) }}"
    return rust_value(args[0])

checks = ["fn main() {", "let shared = [\"1.5\".to_owned()];"]
checks.append("let cells = [" + ", ".join(map(source_cell, fixture["cells"])) + "];")
values = ", ".join(map(rust_value, fixture["pasted"]))
for case in fixture["cases"]:
    locale = {None:"None", "en":"Some(Locale::En)", "de":"Some(Locale::De)"}[case["locale"]]
    checks += [
        f"let locale = {locale};",
        "let fields = cells.iter().map(|value| clipboard_text(value, &shared, locale)).collect::<Vec<_>>();",
        f"assert_eq!(fields, {to_rust(case['fields'])});",
        "let tsv = tab_separated(&[fields]);",
        f"assert_eq!(decode_text_rows(&tsv, locale).unwrap(), vec![vec![{values}]]);",
        'println!("{}", tsv);',
    ]
checks.append("}")

def run(implementation, directory):
    rust = directory / "copy.rs"
    rust.write_text("\n".join((harness, existing, implementation, *checks)))
    binary = directory / "copy"
    subprocess.run([Path.home() / ".cargo/bin/rustc", "--edition=2024", "-o", binary, rust], check=True)
    return subprocess.run([binary], capture_output=True, text=True)

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    legacy = run(previous, Path(work))
    assert legacy.returncode and 'left: ["1.5", "1.5", "TRUE", "1,5"' in legacy.stderr, legacy.stderr
    current = run(new, Path(work))
    assert current.returncode == 0, current.stderr

expected_output = StringIO(newline="")
writer = csv.writer(expected_output, delimiter="\t", lineterminator="\n")
writer.writerows(case["fields"] for case in fixture["cases"])
assert expected_output.getvalue() == current.stdout
decoded = list(csv.reader(StringIO(current.stdout, newline=""), delimiter="\t", strict=True))

for fields, case in zip(decoded, fixture["cases"], strict=True):
    locale = case["locale"]
    convert = lambda field: field[1:] if field.startswith("'") else True if field == "TRUE" else float(field.replace(",", ".")) if field == ("1,5" if locale == "de" else "1.5") else field
    values = [convert(field) for field in fields]
    book = Workbook()
    for col, value in enumerate(values, 1):
        cell = book.active.cell(1, col, value)
        if isinstance(value, str):
            cell.data_type = "s"
    payload = BytesIO()
    book.save(payload)
    payload.seek(0)
    reopened = next(load_workbook(payload).active.iter_rows())
    assert [cell.value for cell in reopened] == fixture["pasted"]
    assert reopened[5].data_type == "s"
print("Actual Rust clipboard projection and paste agree with Python CSV and openpyxl for three locales. The previous projection fails the German and literal-text case.")
