"""🧪 Compare the XLSX draft codec to Python and check its ordinary text allocations."""

import json
import math
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def number(text, locale):
    if locale == "de":
        if "." in text:
            return None
        text = text.replace(",", ".")
    if not re.fullmatch(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?", text):
        return None
    result = float(text)
    return result if math.isfinite(result) else None


def boolean(text, locale):
    values = {"TRUE": True, "FALSE": False}
    if locale == "de":
        values.update(WAHR=True, FALSCH=False)
    return values.get(text.upper()) if text.isascii() else None


def canonical(text, locale):
    if not locale or not text or text.startswith(("=", "'")):
        return text
    value = boolean(text, locale)
    if value is not None:
        return "TRUE" if value else "FALSE"
    value = number(text, locale)
    if value is not None:
        return format(value, ".15g")
    return "'" + text if number(text, "") is not None else text


def display(text, locale):
    if not text or text.startswith(("=", "'")) or boolean(text, locale) is not None or number(text, locale) is not None:
        return "'" + text
    return text


def definition(source, label):
    match = re.search(rf"^(?:pub(?:\(crate\))? )?fn {label}\(", source, re.MULTILINE)
    assert match, label
    return source[match.start():].split("\n}\n", 1)[0] + "\n}\n"


ticket = Path(__file__).parent
root = ticket.resolve().parents[6]
base = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
editor = (base / "✏️editor/🦀️.rs").read_text()
formats = (base / "🧬️schema/💡️inferences/🔢️number-format/🦀️.rs").read_text()
fixtures = base / "✏️editor/🧪️tests/🧫️fixtures"
checks = []
for basename, compare, field in [
    ("🌐️canonical-cell-text", canonical, "canonical"),
    ("🌐️cell-text-display", display, "display"),
]:
    cases = json.loads((fixtures / basename / "🔣️.json").read_text())["cases"]
    for case in cases:
        text, locale, expected = case["text"], case["locale"], case[field]
        assert compare(text, locale) == expected, case
        raw, code, want = [json.dumps(value, ensure_ascii=False) for value in (text, locale, expected)]
        call = f"xlsx_canonical_cell_text({raw}, {code})" if field == "canonical" else f"spell_xlsx_text({raw}, Locale::parse({code}))"
        checks.append(f"assert_eq!({call}, {want});")
number_cases = json.loads((base / "🧪️tests/🧫️fixtures/🔢️number-format/📊️display.json").read_text())["cases"]
for case in number_cases:
    code = json.dumps(case["formatCode"], ensure_ascii=False)
    value = float(case["value"])
    arguments = f"XlsxCellNumberFormat {{ format_id: {case['id']}, format_code: Some({code}.into()), date_system: None }}"
    for key, locale in [("en", "En"), ("de", "De")]:
        expected = json.dumps(case[key], ensure_ascii=False)
        checks.append(f"assert_eq!(format_standard_number({value}, &{arguments}, Locale::{locale}).as_deref(), Some({expected}));")
program = """
use std::{alloc::{GlobalAlloc, Layout, System}, hint::black_box, sync::atomic::{AtomicUsize, Ordering}};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Locale { En, De }
extern crate self as semio_ui_locale;
pub struct XlsxCellNumberFormat { format_id: u32, format_code: Option<String>, date_system: Option<()> }
fn format_date(_: f64, _: u32, _: ()) -> Option<String> { None }
fn format_time(_: f64, _: u32) -> Option<String> { None }
impl Locale {
    fn parse(code: &str) -> Option<Self> {
        match code { "en" => Some(Self::En), "de" => Some(Self::De), _ => None }
    }
}
struct Counter;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: Counter = Counter;
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}
"""
program += re.search(r"^enum CellDraft[^\n]+", editor, re.MULTILINE)[0] + "\n"
program += "\n".join(definition(editor, label) for label in (
    "parse_xlsx_number", "spell_xlsx_text", "classify_cell_draft", "parse_xlsx_boolean", "xlsx_canonical_cell_text",
))
program += "\n".join(definition(formats, label) for label in ("xlsx_decimal_separator", "format_xlsx_number", "builtin", "format_standard_number", "rounded_decimal_digits", "format_scientific"))
program += "\nfn main() {\n" + "\n".join(checks) + """
assert!(matches!(classify_cell_draft("=1", None), CellDraft::Formula("1")));
let style = XlsxCellNumberFormat { format_id: 39, format_code: Some("#,##0.00;(#,##0.00)".into()), date_system: None };
let before = ALLOCATIONS.load(Ordering::Relaxed);
let rendered = black_box(format_standard_number(black_box(-1234.567), &style, Locale::De).unwrap());
let after = ALLOCATIONS.load(Ordering::Relaxed);
assert_eq!(rendered, "(1.234,57)");
assert_eq!(after - before, 2);
for locale in [None, Some(Locale::En), Some(Locale::De)] {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let text = black_box(spell_xlsx_text(black_box("Ordinary worksheet text"), locale));
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    assert_eq!(text, "Ordinary worksheet text");
    assert_eq!(after - before, 1);
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let value = black_box(parse_xlsx_number(black_box("125"), locale));
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    assert_eq!(value, Some(125.0));
    assert_eq!(after - before, 0);
}
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="draft-codec-", dir=generated) as work:
    binary = Path(work) / ("check.exe" if sys.platform == "win32" else "check")
    subprocess.run(["rustc", "--edition=2021", "-O", "-o", str(binary), "-"], input=program.encode(), check=True)
    subprocess.run([str(binary)], check=True)
print(f"{len(checks) - 2 * len(number_cases)} draft cases matched Python, and {2 * len(number_cases)} styled numbers matched the LibreOffice fixture.")
print("Ordinary text used one allocation, integer parsing used zero, and fixed-decimal presentation used two.")
