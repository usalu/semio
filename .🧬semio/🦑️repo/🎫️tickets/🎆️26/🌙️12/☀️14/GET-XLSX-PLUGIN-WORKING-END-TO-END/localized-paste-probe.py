from decimal import Decimal
from io import BytesIO, StringIO
from pathlib import Path
import csv
import json
import re
import subprocess
import tempfile

from openpyxl import Workbook, load_workbook

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
clipboard = base / "✏️editor/📋️clipboard"
fixture = json.loads((clipboard / "🧪️tests/🧫️fixtures/localized-paste.json").read_text())
source = (clipboard / "🦀️.rs").read_text()
cell_value = (base / "🧬️schema/💡️inferences/🔢️number-format/cell-value.rs").read_text()

def section(source, start, end):
    return source[source.index(start):source.index(end, source.index(start))]

actual = "\n".join((
    section(source, "pub fn parse_tab_separated", "fn project_clipboard_selection"),
    section(source, "fn decode_text_rows", "fn decode("),
    section(cell_value, "pub(crate) fn xlsx_decimal_separator", "/// 🔢️ Displays one number"),
    section(cell_value, "pub(crate) fn parse_xlsx_number", "/// 🔤️ Spells literal text"),
    section(cell_value, "pub fn parse_xlsx_cell_value", "/// 🌐️ Rewrites one typed"),
))
harness = """
use std::borrow::Cow;
#[derive(Clone, Copy, PartialEq)]
pub enum Locale { De, En }
#[derive(Debug, PartialEq)]
pub enum XlsxCellValue {
    Empty, InlineString(String), Number(f64), Boolean(bool),
    Formula { expr: String, cached: Option<Box<XlsxCellValue>> },
}
type ClipboardError = String;
fn invalid(message: &str) -> String { message.into() }
fn formula_from_german(_: &str) -> Option<String> { None }
fn workbook_storage_formula(text: &str) -> Cow<'_, str> { Cow::Borrowed(text) }
const CLIPBOARD_TEXT_MAX_BYTES: usize = 1 << 20;
"""
harness += next(line for line in source.splitlines() if line.startswith("pub const MAX_CELLS:")) + "\n"

def rust_value(value):
    if isinstance(value, bool):
        return f"XlsxCellValue::Boolean({str(value).lower()})"
    if isinstance(value, (float, int)):
        return f"XlsxCellValue::Number({float(value)})"
    return f"XlsxCellValue::InlineString({json.dumps(value, ensure_ascii=False)}.into())"

def rust_case(case):
    locale = {None:"None", "en":"Some(Locale::En)", "de":"Some(Locale::De)"}[case["locale"]]
    result = ", ".join(rust_value(value) for value in case["values"])
    return f"assert_eq!(decode_text_rows(INPUT, {locale}).unwrap(), vec![vec![{result}]]);"

def run_rust(implementation, work):
    directory = Path(work)
    rs = directory / "clipboard.rs"
    program = [harness, implementation, f"const INPUT: &str = {json.dumps(fixture['input'], ensure_ascii=False)};", "fn main() {"]
    program += [rust_case(case) for case in fixture["cases"]]
    program += [f"assert!(decode_text_rows({json.dumps(chr(34) + 'incomplete')}, Some(Locale::De)).is_err());", 'assert!(decode_text_rows(&"1".repeat(CLIPBOARD_TEXT_MAX_BYTES + 1), None).is_err());', "}"]
    rs.write_text("\n".join(program))
    binary = directory / "clipboard"
    subprocess.run([Path.home() / ".cargo/bin/rustc", "--edition=2024", "-A", "unused_variables", "-o", binary, rs], check=True)
    return subprocess.run([binary], capture_output=True, text=True)

def independent_value(text, locale):
    if text.startswith("'"):
        return text[1:]
    upper = text.upper()
    if upper == "TRUE" or locale == "de" and upper == "WAHR":
        return True
    if upper == "FALSE" or locale == "de" and upper == "FALSCH":
        return False
    separator = "," if locale == "de" else "."
    mark = re.escape(separator)
    if re.fullmatch(rf"[+-]?(?:\d+(?:{mark}\d*)?|{mark}\d+)(?:[eE][+-]?\d+)?", text):
        return float(Decimal(text.replace(separator, ".")))
    return text

def assert_xlsx_result(values, expected):
    book = Workbook()
    book.active.append(values)
    output = BytesIO()
    book.save(output)
    output.seek(0)
    cells = next(load_workbook(output).active.iter_rows())
    for cell, value in zip(cells, expected, strict=True):
        assert cell.value == value
        kind = "b" if isinstance(value, bool) else "n" if isinstance(value, (float, int)) else "s"
        assert cell.data_type == kind

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    legacy = actual.replace("parse_xlsx_cell_value(&text, locale)", "parse_xlsx_cell_value(&text, None)")
    assert legacy != actual
    failed = run_rust(legacy, work)
    assert failed.returncode != 0 and "InlineString(\"1,5\")" in failed.stderr, failed.stderr
    result = run_rust(actual, work)
    assert result.returncode == 0, result.stderr

rows = list(csv.reader(StringIO(fixture["input"], newline=""), delimiter="\t", strict=True))
assert len(rows) == 1
for case in fixture["cases"]:
    values = [independent_value(value, case["locale"]) for value in rows[0]]
    assert_xlsx_result(values, case["values"])
assert_xlsx_result(fixture["native"], fixture["native"])

print("Actual Rust TSV decoding passed German, English and context-free cases, capacities and malformed quotes. The earlier invariant decode failed the German case. Independent CSV and openpyxl round-trips agree.")
