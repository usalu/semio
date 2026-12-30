from pathlib import Path
import json
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
page = Path(sys.argv[1])
cases = json.loads((ticket / "all-pages-png-cases.json").read_text())
inspector = (page / "🔎️inspector/🦀️.rs").read_text()
authoring = (page / "✍️authoring/🦀️.rs").read_text()
rows = re.search(r"^pub fn protection_actions\([\s\S]+?\n\}", inspector, re.M)[0]
shape = re.search(r"^pub struct ActionRow \{[\s\S]+?\n\}", inspector, re.M)[0]
language = re.search(r"    let \(kind, language\) = match row.kind.split_once[\s\S]+?\n    \};", inspector)[0]
ranges = re.search(r"^fn page_selection_ranges\([\s\S]+?\n\}", authoring, re.M)[0]
parse = re.search(r"^pub fn parse_page_selection\([\s\S]+?\n\}", authoring, re.M)[0]

db = sqlite3.connect(":memory:")
commands = []
for case in cases:
    locale = case["locale"].capitalize()
    pages = case["pages"]
    selected = list(row[0] for row in db.execute("with recursive pages(n) as (select 0 union all select n+1 from pages where n+1 < ?) select n from pages order by n", (pages,)))
    assert selected == list(range(pages))
    if case["all"] is None:
        expected = "None"
    else:
        expected = "Some((" + json.dumps(case["all"], ensure_ascii=False) + ", &" + str(selected) + "))"
    commands.append(f'test({pages}, Locale::{locale}, {case["current"]}, {expected});')
db.close()

unit = r'''
#[derive(Clone, Copy)]
enum Locale { En, De }
fn pick_label(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale { Locale::En => en, Locale::De => de }
}
pub struct PdfSnapshot { pages: Vec<()>, encryption: Option<()> }
type Fault = String;
fn fault(message: impl Into<String>) -> Fault { message.into() }
SHAPE
ROWS
RANGES
PARSE
fn arguments(row: &ActionRow) -> (&str, Option<&str>) {
    LANGUAGE
    (kind, language)
}
fn test(pages: usize, locale: Locale, current: usize, expected: Option<(&str, &[usize])>) {
    let snapshot = PdfSnapshot { pages: vec![(); pages], encryption: None };
    let rows = protection_actions(&snapshot, current, locale);
    let this = rows.iter().find(|row| row.id == "pdf-export-png").unwrap();
    assert_eq!(this.page, current);
    assert!(this.extra.is_empty());
    assert_eq!(this.numbers, [("x", 150.0)]);
    let expected_locale = match locale { Locale::En => "en", Locale::De => "de" };
    match (rows.iter().find(|row| row.id == "pdf-export-all-png"), expected) {
        (None, None) => {}
        (Some(row), Some((label, selected))) => {
            assert_eq!(row.label, label);
            assert_eq!(row.action, "export-document");
            assert_eq!(row.numbers, [("x", 150.0)]);
            assert_eq!(arguments(row), ("png", Some(expected_locale)));
            assert_eq!(parse_page_selection(&row.extra, pages).unwrap(), selected);
        }
        _ => panic!("all pages PNG action must match the document length"),
    }
}
fn main() { COMMANDS }
'''
for symbol, code in [("SHAPE", shape), ("ROWS", rows), ("LANGUAGE", language), ("RANGES", ranges), ("PARSE", parse), ("COMMANDS", "\n".join(commands))]:
    unit = unit.replace(symbol, code)
with tempfile.TemporaryDirectory(prefix="all-pages-png-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "all_pages.rs"
    source.write_text(unit)
    out = work / ("all_pages.exe" if sys.platform == "win32" else "all-pages")
    rustc = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    subprocess.run(rustc + ["-o", str(out)], check=True)
    subprocess.run([str(out)], check=True)
    subprocess.run(rustc + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "all-pages.rmeta")], check=True)

print(f"{len(cases)} exact EN/DE action cases matched SQLite page selection expectations")
