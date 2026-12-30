"""📏 Compare baseline and current worksheet-slot allocation against shared cases."""

import json
import pathlib
import subprocess
import sys
import tempfile

ticket = pathlib.Path(__file__).parent
owner = pathlib.Path(sys.argv[1]).resolve()
fixture = json.loads((owner / "sheet-slot-cases.json").read_text())
entries = []
for case in fixture:
    count = case.get("series")
    ids = list(range(1, count + 1)) if count else case["ids"]
    xml = [f"xl/worksheets/sheet{i}.xml" for i in ids] if count else case["xml"]
    opc = [] if count else case["opc"]
    fields = (*case["expected"], case["workbook"], ",".join(map(str, ids)), ",".join(xml), ",".join(opc))
    entries.append("\t".join(map(str, fields)))
mode = sys.argv[2]
if mode == "before":
    source = (owner / "🦀️.rs").read_text()
    start = source.index("    let sheet_id = (1u64..)")
    stop = source.index("\n    let mut taken", start)
    implementation = """
struct Entry { sheet_id: Option<u64> }
struct Sheets { entries: Vec<Entry> }
struct Parts<'a> { paths: &'a [&'a str] }
impl Parts<'_> {
    fn part(&self, path: &str) -> Option<&&str> {
        self.paths.iter().find(|value| **value == path.trim_start_matches('/'))
    }
}
struct Snapshot<'a> { xml: Parts<'a>, opc: Parts<'a> }
impl Snapshot<'_> {
    fn xml_part(&self, path: &str) -> Option<&&str> { self.xml.part(path) }
}
fn run(workbook_path: &str, ids: &[u64], xml: &[&str], opc: &[&str]) -> (u64, String, String) {
    let sheets = Sheets { entries: ids.iter().map(|id| Entry { sheet_id: Some(*id) }).collect() };
    let snapshot = Snapshot { xml: Parts { paths: xml }, opc: Parts { paths: opc } };
""" + source[start:stop] + """
    (sheet_id, part_path, target)
}
"""
else:
    source_path = json.dumps(str(owner / "sheet-slot-identity.rs"), ensure_ascii=False)
    vocabulary = json.dumps(str(owner.parents[1] / "🗣️vocabulary/sheet-id.rs"), ensure_ascii=False)
    ordinal = json.dumps(str(owner.parents[1] / "🗣️vocabulary/worksheet-part-ordinal.rs"), ensure_ascii=False)
    selection = json.dumps(str(owner.parents[1] / "🗣️vocabulary/worksheet-part-selection.rs"), ensure_ascii=False)
    implementation = f"""
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards {{ pub mod v_ecma_376 {{ pub mod subsets {{ pub mod base {{ pub mod schema {{ pub mod vocabulary {{
    #[path = {vocabulary}] pub mod sheet_id;
    #[path = {ordinal}] mod worksheet_part_ordinal;
    pub use worksheet_part_ordinal::{{WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus}};
    #[path = {selection}] mod worksheet_part_selection;
    pub use worksheet_part_selection::WorksheetPartNameAllocator;
}} }} }} }} }} }}
#[path = {source_path}]
mod actual;
""" + """
fn run(workbook_path: &str, ids: &[u64], xml: &[&str], opc: &[&str]) -> (u64, String, String) {
    let (id, part, target) = actual::sheet_slot_identity(workbook_path, ids.len(), ids.iter().copied(), xml.len() + opc.len(), |index| {
        match index.checked_sub(xml.len()) { Some(index) => opc.get(index).copied(), None => xml.get(index).copied() }
    }).unwrap();
    (u64::from(id), part, target)
}
"""

runner = r"""
use std::{io::{self, BufRead}, time::Instant};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        let ids: Vec<u64> = fields[4].split(',').map(|value| value.parse().unwrap()).collect();
        let parts = |field: usize| fields[field].split(',').filter(|value| !value.is_empty()).collect::<Vec<_>>();
        let xml = parts(5);
        let opc = parts(6);
        let start = Instant::now();
        let result = run(fields[3], &ids, &xml, &opc);
        let elapsed = start.elapsed();
        assert_eq!(result, (fields[0].parse().unwrap(), fields[1].into(), fields[2].into()));
        if ids.len() > 4000 {
            println!("{} existing sheets: {:.3}ms", ids.len(), elapsed.as_secs_f64() * 1000.0);
        }
    }
}
"""
import re
import sqlite3

ordinal_fixtures = json.loads((owner.parents[1] / "🗣️vocabulary/worksheet-part-ordinal.json").read_text())
ordinal_checks = []
with sqlite3.connect(":memory:") as sql:
    for case in ordinal_fixtures:
        path = case["path"].lstrip("/")
        match = re.search(r"sheet([1-9][0-9]*)\.xml$", path, re.IGNORECASE | re.ASCII)
        ordinal = int(match[1]) if match else None
        if ordinal is not None:
            candidate = f"{case['prefix']}worksheets/sheet{ordinal}.xml"
            if ordinal > 2**64 - 1 or not sql.execute("select ? collate nocase = ?", (path, candidate)).fetchone()[0]:
                ordinal = None
        assert ordinal == case.get("ordinal"), case
        encode_bytes = lambda value: "&[" + ",".join(str(byte) for byte in value.encode()) + "]"
        expected = f"WorksheetPartOrdinalStatus::Occupied({ordinal})" if ordinal is not None else "WorksheetPartOrdinalStatus::Other"
        ordinal_checks.append(f"check_ordinal({encode_bytes(case['prefix'])}, {encode_bytes(case['path'])}, {expected});")

ordinal_proof = r"""
use standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus};
fn check_ordinal(prefix: &[u8], path: &[u8], expected: WorksheetPartOrdinalStatus) {
    for grant in [1, 2, 7, usize::MAX] {
        let mut cursor = WorksheetPartOrdinalCursor::default();
        assert_eq!(cursor.advance(prefix, path, 0), (0, WorksheetPartOrdinalStatus::Pending));
        let mut total = 0;
        let actual = (0..256).find_map(|_| {
            let (work, status) = cursor.advance(prefix, path, grant);
            assert!(work <= grant);
            total += work;
            (status != WorksheetPartOrdinalStatus::Pending).then_some(status)
        }).unwrap();
        assert!(total <= path.len());
        assert_eq!(actual, expected);
        assert_eq!(cursor.advance(prefix, path, 0), (0, actual));
    }
}
fn check_paths() {
""" + "\n".join(ordinal_checks) + "}\n"

selection_fixture = json.loads((owner.parents[1] / "🗣️vocabulary/worksheet-part-selection.json").read_text())
selection_checks = []
with sqlite3.connect(":memory:") as sql:
    sql.execute("create table occupied (name text collate nocase primary key)")
    for case in selection_fixture:
        workbook = case["workbook"]
        parent = workbook.rsplit("/", 1)[0] + "/" if "/" in workbook else ""
        names = [f"xl/worksheets/sheet{i}.xml" for i in range(1, case["dense"] + 1)] if "dense" in case else case["xml"] + case["opaque"] + case["overrides"]
        sql.execute("delete from occupied")
        sql.executemany("insert or ignore into occupied values (?)", [(name.lstrip("/"),) for name in names])
        next_ordinal = next(i for i in range(1, len(names)+2) if sql.execute("select 1 from occupied where name=?", (f"{parent}worksheets/sheet{i}.xml",)).fetchone() is None)
        assert next_ordinal == case["expect"], case
        raw = ", ".join(json.dumps(name, ensure_ascii=False) for name in names)
        selection_checks.append(f'check_selection({json.dumps(workbook, ensure_ascii=False)}.as_bytes(), &[{raw}], {next_ordinal});')
selection_proof = r"""
use standards::v_ecma_376::subsets::base::schema::vocabulary::WorksheetPartNameAllocator;
fn check_selection(workbook: &[u8], names: &[&str], expected: usize) {
    for grant in [1, 2, 7, 64, usize::MAX] {
        let mut allocator = WorksheetPartNameAllocator::default();
        let mut words = vec![u64::MAX; WorksheetPartNameAllocator::required_words(names.len()).unwrap()];
        let part = |index: usize| names.get(index).copied();
        assert!(allocator.advance(workbook, names.len(), part, &mut [], 1).is_err());
        assert_eq!(allocator.advance(workbook, names.len(), part, &mut words, 0), Ok((0, None)));
        let actual = (0..4096).find_map(|_| {
            let (work, ordinal) = allocator.advance(workbook, names.len(), part, &mut words, grant).unwrap();
            assert!(work <= grant);
            ordinal
        }).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(allocator.advance(workbook, names.len(), part, &mut words, 0), Ok((0, Some(expected))));
    }
}
fn check_selections() {
""" + "\n".join(selection_checks) + "}\n"

rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    audited = ordinal_proof + selection_proof + runner.replace("fn main() {", "fn main() { check_paths(); check_selections();") if mode != "before" else runner
    path.write_text(implementation + audited)
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-O", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], input="\n".join(entries) + "\n", text=True, check=True)
print(f"{mode}: {len(fixture)} worksheet-slot cases passed")
if mode != "before":
    print(f"Actual part-ordinal cursor matched SQLite NOCASE in {len(ordinal_fixtures) * 4} grant cases")
    print(f"Actual package part allocation matched SQLite NOCASE in {len(selection_fixture) * 5} grant cases")
