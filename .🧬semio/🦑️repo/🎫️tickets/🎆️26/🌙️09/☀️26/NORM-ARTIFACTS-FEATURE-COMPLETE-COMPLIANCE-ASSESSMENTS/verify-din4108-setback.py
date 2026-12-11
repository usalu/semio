import csv
import pathlib
import sqlite3
import subprocess
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
fixture = next(root.glob("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/**/🌉️bb-2-thermal-bridges/setback.tsv"))
with fixture.open(encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source, delimiter="\t"))
production = fixture.with_name("detail-corrigendum.rs").read_text(encoding="utf-8")
rule = production[production.index("fn setback_status("):production.index("\nfn evaluate_setback(")]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din4108-setback.rs"
binary = source.with_suffix(".exe")
source.write_text(rule + r'''
use std::io::{self, BufRead};
#[derive(Debug)]
enum CheckStatus { Pass, Fail, UnverifiedBasis }
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        println!("{:?}", setback_status(fields[0], fields[1], fields[2].parse().ok()));
    }
}
''', encoding="utf-8")
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustc", "--"]
subprocess.run(compiler + ["--edition", "2024", str(source), "-o", str(binary)], check=True, cwd=root)
inputs = "".join("\t".join(row[key] for key in ("figure", "evidence", "setback_mm")) + "\n" for row in rows)
statuses = subprocess.check_output([binary], text=True, input=inputs).splitlines()
assert len(rows) == len(statuses)
connection = sqlite3.connect(":memory:")
for row, production_status in zip(rows, statuses):
    value = float(row["setback_mm"]) if row["setback_mm"] else None
    result = connection.execute("SELECT CASE WHEN ? NOT IN ('375','376') OR trim(?) = '' OR ? IS NULL OR NOT (? BETWEEN 0 AND 1.7976931348623157e308) THEN 'UnverifiedBasis' WHEN ? <= 300 THEN 'Pass' ELSE 'Fail' END", (row["figure"], row["evidence"], value, value, value)).fetchone()[0]
    assert result == production_status == row["status"], row["id"]
print("Production Rust and SQLite agree on", len(rows), "setback cases.")
