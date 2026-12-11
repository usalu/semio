import csv
import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile


fixture, dispatcher = map(Path, sys.argv[1:])
with fixture.open(encoding="utf-8", newline="") as stream:
    vectors = list(csv.DictReader(stream, delimiter="\t"))
db = sqlite3.connect(":memory:")
number = re.compile(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?")


def oracle(vector):
    edits = dict(edit.split("=", 1) for edit in vector["edits"].split(";") if edit)
    if (vector["sheet"], vector["family"]) != ("2", "700") or int(vector["date"]) < 202211:
        return "none"
    index = edits.get("2", "17")
    characteristic = edits.get("36", "3" if int(vector["count"]) >= 36 else "")
    glycol = edits.get("42", "")
    bad = db.execute(
        "select ? not between 1 and 99999, ? not in (1, 2, 3), ?, ?, ? not between 0 and 100",
        (
            int(index) if index.isdecimal() else 0,
            int(characteristic) if characteristic.isdecimal() else (0 if characteristic else 1),
            bool(edits.get("40")),
            bool(edits.get("41")),
            float(glycol) if number.fullmatch(glycol) else (-1 if glycol else 0),
        ),
    ).fetchone()
    return ",".join(str(position) for position, invalid in zip((2, 36, 40, 41, 42), bad) if invalid) or "pass"


root = Path(__file__).parent / "🗑️generated"
root.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="vdi3805-part2-", dir=root) as work:
    source = Path(work) / "probe.rs"
    binary = Path(work) / "probe.exe"
    module = json.dumps(dispatcher.resolve().as_posix(), ensure_ascii=False)
    corpus = json.dumps(fixture.read_text(encoding="utf-8"), ensure_ascii=False)
    source.write_text(rf"""#[path = {module}]
mod checks;
fn main() {{
    for row in {corpus}.lines().skip(1) {{
        let cells = row.split('\t').collect::<Vec<_>>();
        let [id, sheet, family, date, count, edits, _]: [&str; 7] = cells.try_into().unwrap();
        let mut fields = vec![String::new(); count.parse().unwrap()];
        fields[0] = family.into();
        fields[1] = "17".into();
        if fields.len() >= 36 {{ fields[35] = "3".into(); }}
        for edit in edits.split(';').filter(|edit| !edit.is_empty()) {{
            let (position, value) = edit.split_once('=').unwrap();
            fields[position.parse::<usize>().unwrap() - 1] = value.into();
        }}
        let result = checks::published_record_fields(sheet.parse().unwrap(), family, &fields, date.parse().unwrap());
        let verdict = match result {{
            None => "none".into(),
            Some(result) if result.invalid.is_empty() => "pass".into(),
            Some(result) => result.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(","),
        }};
        println!("{{id}}\t{{verdict}}");
    }}
}}
""", encoding="utf-8")
    subprocess.run([os.environ.get("VDI_WITNESS_RUSTC", "rustc"), "--edition=2024", "-o", binary, source], check=True)
    results = dict(line.split("\t") for line in subprocess.check_output([binary.resolve()], text=True).splitlines())
    for vector in vectors:
        assert results[vector["case"]] == oracle(vector) == vector["expected"], vector
    print(f"{len(vectors)} Part 2 cases agree across the production Rust dispatcher and SQLite")
