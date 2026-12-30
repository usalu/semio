from pathlib import Path
import json
import sqlite3
import subprocess
import sys
import xml.etree.ElementTree as ET

owner, output = map(Path, sys.argv[1:])
owner = owner.resolve()
output.mkdir(parents=True, exist_ok=True)
data = json.loads((owner / "bands-fixture.json").read_text())
database = sqlite3.connect(":memory:")
database.create_function("fold", 1, str.lower)
database.create_function("utf16", 1, lambda value: len(value.encode("utf-16-le")) // 2)
database.create_function("forbidden", 1, lambda value: any(c in ":\\/?*[]\ufffe\uffff" or ord(c) < 32 or 127 <= ord(c) < 160 for c in value))
lines = [f'#[path = "{owner / "bands.rs"}"] mod bands;', f'#[path = "{owner / "worksheet-names.rs"}"] mod names;', "use bands::{WorksheetAxisBands, WorksheetBandPlan};", "use names::{WorksheetNameError, validate_worksheet_name};", "fn axis([fixed_end,scroll_start,scroll_end]: [usize; 3]) -> WorksheetAxisBands { WorksheetAxisBands {fixed_end,scroll_start,scroll_end} }", "fn main() {"]
for row in data["plans"]:
    r, c, e = row["rows"], row["columns"], row["extent"]
    oracle = database.execute("select 0<=?1 and ?1<=?2 and ?2<=?3 and ?3<=?7 and 0<=?4 and ?4<=?5 and ?5<=?6 and ?6<=?8 and (?1+?3-?2)*(?4+?6-?5)<=?9", (*r, *c, *e, row["maximum"])).fetchone()[0]
    assert bool(oracle) == row["admitted"], row
    lines.append(f'assert_eq!(WorksheetBandPlan::new(axis({r}), axis({c}), {e[0]}, {e[1]}, {row["maximum"]}).is_some(), {str(row["admitted"]).lower()});')
    if oracle:
        lines.append(f"let plan = WorksheetBandPlan::new(axis({r}), axis({c}), {e[0]}, {e[1]}, {row['maximum']}).unwrap();")
        for axis_name, bounds, extent in [("rows", r, e[0]), ("columns", c, e[1])]:
            ordered = list(range(bounds[0])) + list(range(bounds[1], bounds[2]))
            lines.append(f"assert_eq!(plan.{axis_name}().len(), {len(ordered)});")
            lines.append(f"assert_eq!(plan.{axis_name}().ranges().into_iter().flatten().collect::<Vec<_>>(), vec!{ordered});")
            lines.append(f"assert_eq!((0..{extent}).filter(|&coordinate| plan.{axis_name}().contains(coordinate)).collect::<Vec<_>>(), vec!{ordered});")
for row in data["names"]:
    name, peers = row["name"], row["peers"]
    oracle = database.execute("""select case when trim(?1)='' or utf16(?1)>31 or substr(?1,1,1)=char(39) or substr(?1,-1)=char(39) or forbidden(?1) then 'invalid' when exists(select 1 from json_each(?2) where fold(value)=fold(?1)) then 'duplicate' else 'ok' end""", (name, json.dumps(peers))).fetchone()[0]
    assert oracle == row["expected"], row
    literal = lambda value: json.dumps(value, ensure_ascii=False)
    peer_slice = "[" + ",".join(map(literal, peers)) + "]"
    want = {"ok":"Ok(())", "invalid":"Err(WorksheetNameError::Invalid)", "duplicate":"Err(WorksheetNameError::Duplicate)"}[oracle]
    lines.append(f'assert_eq!(validate_worksheet_name({literal(name)}, {peer_slice}.iter().copied()), {want});' if peers else f'assert_eq!(validate_worksheet_name({literal(name)}, std::iter::empty::<&str>()), {want});')
coordinates = []
for cell in ET.fromstring(data["worksheetXml"]).findall(".//{*}c"):
    name = cell.get("r")
    coordinates.append((int(name[1:]), ord(name[0])-65))
database.execute("create table cells (row integer, col integer)")
database.executemany("insert into cells values (?,?)", coordinates)
r, c = data["rows"], data["columns"]
matches = database.execute("select row,col from cells where (row-1 < ?1 or row-1 >= ?2 and row-1 < ?3) and (col < ?4 or col >= ?5 and col < ?6) order by row,col", (r["fixedEnd"], r["scrollStart"], r["scrollEnd"], c["fixedEnd"], c["scrollStart"], c["scrollEnd"])).fetchall()
assert list(map(list,matches)) == data["cells"]
database.close()
lines += ["assert!(WorksheetBandPlan::new(axis([usize::MAX, usize::MAX, usize::MAX]), axis([2, 2, 2]), usize::MAX, 2, usize::MAX).is_none());", "}"]
source, executable = output / "xlsx-workbook-probe.rs", output / "xlsx-workbook-probe"
source.write_text("\n".join(lines))
subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", str(source), "-o", str(executable)], check=True)
subprocess.run([str(executable.resolve())], check=True)
print(f"Passed {len(data['plans'])} band plans, {len(data['names'])} worksheet names, and {len(matches)} independent cell addresses")
