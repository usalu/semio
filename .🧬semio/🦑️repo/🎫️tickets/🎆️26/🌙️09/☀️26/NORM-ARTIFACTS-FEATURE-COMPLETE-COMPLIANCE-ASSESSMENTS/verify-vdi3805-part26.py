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
number = re.compile(r"\+?[0-9]+")


def oracle(vector):
    edits = dict(edit.split("=", 1) for edit in vector["edits"].split(";") if edit)
    date = int(vector["date"])
    if vector["family"] != "700" or date < 201810:
        return "scope"
    index = edits.get("2", "1")
    energy_class = edits.get("26", "")
    invalid = db.execute(
        "select ? not between 1 and 99999, ? is not null and ? not between 1 and ?",
        (
            int(index) if number.fullmatch(index) else 0,
            energy_class or None,
            int(energy_class) if number.fullmatch(energy_class) else 0,
            10 if date >= 201911 else 9,
        ),
    ).fetchone()
    return ",".join(str(position) for position, bad in zip((2, 26), invalid) if bad) or "-"


generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="vdi-part26-", dir=generated) as work:
    source = Path(work) / "probe.rs"
    binary = Path(work) / "probe.exe"
    module = json.dumps(dispatcher.resolve().as_posix(), ensure_ascii=False)
    corpus = json.dumps(fixture.read_text(encoding="utf-8"), ensure_ascii=False)
    source.write_text(rf"""#[path = {module}]
mod checks;
fn main() {{
    for row in {corpus}.lines().skip(1) {{
        let cells = row.split('\t').collect::<Vec<_>>();
        let [id, family, date, count, edits, _]: [&str; 6] = cells.try_into().unwrap();
        let mut fields = vec![String::new(); count.parse().unwrap()];
        fields[0] = family.into();
        fields[1] = "1".into();
        for edit in edits.split(';').filter(|edit| !edit.is_empty()) {{
            let (position, value) = edit.split_once('=').unwrap();
            fields[position.parse::<usize>().unwrap() - 1] = value.into();
        }}
        let result = checks::published_record_fields(26, family, &fields, date.parse().unwrap());
        let verdict = match result {{
            None => "scope".into(),
            Some(result) if result.invalid.is_empty() => "-".into(),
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
    print(f"{len(vectors)} Part 26 cases agree across the production Rust dispatcher and SQLite")
