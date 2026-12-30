import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
page = Path(sys.argv[1])
cases = json.loads((ticket / "all-pages-svg-cases.json").read_text())

def excerpt(path, pattern):
    return re.search(pattern + r"[\s\S]+?\n\}", path.read_text(), re.M)[0]

inspector = page / "🔎️inspector/🦀️.rs"
authoring = page / "✍️authoring/🦀️.rs"
exporter = page / "📤️export/🦀️.rs"
docs = page.parent / "📄️document/🦀️.rs"
parts = [
    excerpt(inspector, r"^pub struct ActionRow \{"),
    excerpt(inspector, r"^pub fn protection_actions\("),
    excerpt(authoring, r"^fn page_selection_ranges\("),
    excerpt(authoring, r"^pub fn parse_page_selection\("),
    excerpt(page / "🔭️view/🔢️page-number/🦀️.rs", r"^pub struct PageNumberRange"),
    excerpt(page / "🔭️view/🔢️page-number/🦀️.rs", r"^pub fn page_index"),
    excerpt(docs, r"^pub fn page_fault"),
    excerpt(docs, r"^pub fn resolve_page\("),
    excerpt(exporter, r"^pub fn export_request\("),
]

def quote(s):
    return json.dumps(s, ensure_ascii=False)

def literal(value):
    if value is None:
        return "Value::Null"
    if isinstance(value, bool):
        return "Value::Other"
    if isinstance(value, str):
        return f"Value::String({quote(value)}.into())"
    return f"Value::Number({value})"

commands = []
for locale, pages, focus, label in cases["rows"]:
    option = "None" if label is None else f"Some({quote(label)})"
    commands.append(f'test_rows(Locale::{locale.title()}, {pages}, {focus}, {option});')
with sqlite3.connect(":memory:") as db:
    for payload, selection in cases["requests"]:
        fields = ", ".join(f"({quote(name)}, {literal(value)})" for name, value in payload.items())
        if selection is None:
            expected = "None"
        else:
            db.execute("create temp table if not exists selected (position integer, number integer)")
            db.execute("delete from selected")
            db.executemany("insert into selected values (?,?)", enumerate(n + 1 for n in selection))
            indices = [row[0] for row in db.execute("select number-1 from selected order by position")]
            expected = f"Some(&{indices})"
        commands.append(f'test_request(&[{fields}], {quote(payload["object"])}, {expected});')

prelude = r'''
use std::cell::RefCell;
#[derive(Clone, Copy)]
enum Locale { En, De }
fn pick_label(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale { Locale::En => en, Locale::De => de }
}
pub struct PdfSnapshot { pages: Vec<()>, encryption: Option<()> }
#[derive(Debug)]
pub struct Fault(String);
impl Fault {
    fn with_param(self, _: &str, _: impl ToString) -> Self { self }
}
enum PdfFault { NumberInvalid, PageNumberOutOfRange }
fn fault(message: impl Into<String>) -> Fault { Fault(message.into()) }
fn refuse(_: PdfFault, message: impl Into<String>) -> Fault { fault(message) }
fn png_resolution(_: Option<f64>) -> Result<u32, Fault> { panic!("unexpected PNG request") }
#[derive(Clone)]
enum Value { Null, Number(u64), String(String), Object(Vec<(&'static str, Value)>), Other }
impl Value {
    fn get(&self, key: &str) -> Option<&Value> {
        let Self::Object(entries) = self else { return None };
        entries.iter().find(|(name, _)| *name == key).map(|(_, value)| value)
    }
    fn as_str(&self) -> Option<&str> {
        if let Self::String(text) = self { Some(text) } else { None }
    }
    fn as_u64(&self) -> Option<u64> {
        if let Self::Number(number) = self { Some(*number) } else { None }
    }
    fn as_f64(&self) -> Option<f64> { self.as_u64().map(|number| number as f64) }
}
thread_local! { static ARGUMENTS: RefCell<Vec<(&'static str, Value)>> = RefCell::default(); }
mod serde_json {
    use super::*;
    pub fn from_str(_: &str) -> Result<Value, &'static str> {
        Ok(Value::Object(ARGUMENTS.with(|values| values.take())))
    }
}
fn test_rows(locale: Locale, pages: usize, focus: usize, expected: Option<&str>) {
    let snapshot = PdfSnapshot { pages: vec![(); pages], encryption: None };
    let rows = protection_actions(&snapshot, focus, locale);
    if pages == 0 {
        assert_eq!(rows.iter().map(|row| row.id).collect::<Vec<_>>(), ["pdf-protect"]);
        let protected = PdfSnapshot { pages: Vec::new(), encryption: Some(()) };
        let protected = protection_actions(&protected, focus, locale);
        assert_eq!(protected.iter().map(|row| row.id).collect::<Vec<_>>(), ["pdf-protect", "pdf-unprotect"]);
        return;
    }
    let this = rows.iter().find(|row| row.id == "pdf-export-svg").unwrap();
    assert_eq!((this.page, this.action, this.kind, this.extra.as_str()), (focus, "export-document", "svg", ""));
    let all = rows.iter().find(|row| row.id == "pdf-export-all-svg");
    assert_eq!(all.map(|row| row.label), expected);
    if let Some(row) = all {
        assert_eq!((row.action, row.kind, row.extra.as_str()), ("export-document", "svg", "all"));
        assert!(row.numbers.is_empty());
    }
}
fn test_request(input: &[(&'static str, Value)], format: &str, expected: Option<&[usize]>) {
    let snapshot = PdfSnapshot { pages: vec![(); 3], encryption: None };
    ARGUMENTS.with(|values| values.replace(input.to_vec()));
    let output = export_request(&snapshot, "");
    if let Some(expected) = expected {
        let (actual, selection, resolution) = output.unwrap();
        assert_eq!((actual.as_str(), selection.as_slice(), resolution), (format, expected, None));
    } else {
        assert!(output.is_err());
    }
}
'''
unit = "\n".join([prelude, *parts, "fn main() {", *commands, "}"])
with tempfile.TemporaryDirectory(prefix="all-svg-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "all_svg.rs"
    source.write_text(unit)
    out = work / ("all-svg.exe" if sys.platform == "win32" else "all-svg")
    rustc = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    subprocess.run(rustc + ["-o", str(out)], check=True)
    subprocess.run([str(out)], check=True)
    subprocess.run(rustc + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "all-svg.rmeta")], check=True)

print(f'{len(cases["rows"])} exact EN/DE action cases and {len(cases["requests"])} mounted request routes matched independent selection cases')
