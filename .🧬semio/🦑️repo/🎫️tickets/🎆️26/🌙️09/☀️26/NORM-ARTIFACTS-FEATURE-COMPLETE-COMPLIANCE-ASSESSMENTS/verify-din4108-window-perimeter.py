import csv
import pathlib
import sqlite3
import subprocess
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
fixture = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/**/🪟️window/perimeter.tsv'))
connection = sqlite3.connect(':memory:')
with fixture.open(encoding='utf-8', newline='') as source:
    rows = list(csv.DictReader(source, delimiter='\t'))
production = fixture.with_name("🦀️.rs").read_text(encoding="utf-8")
rule = production[production.index("fn sequence_status("):production.index("\n/// 🪟️ Assessment")]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din4108-window-perimeter.rs"
binary = source.with_suffix(".exe")
source.write_text(rule + r'''
use std::io::{self, BufRead};
#[derive(Debug)]
enum CheckStatus { Pass, Fail, UnverifiedBasis }
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        println!("{:?}", perimeter_status(fields[0], fields[1], fields[2]));
    }
}
''', encoding="utf-8")
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustc", "--"]
subprocess.run(compiler + ["--edition", "2024", str(source), "-o", str(binary)], check=True, cwd=root)
inputs = "".join("\t".join(row[key] for key in ("detail", "evidence", "perimeter")) + "\n" for row in rows)
statuses = subprocess.check_output([binary], text=True, input=inputs).splitlines()
assert len(rows) == len(statuses)
for row, production_status in zip(rows, statuses):
    actual = connection.execute("SELECT CASE WHEN trim(?) = '' OR trim(?) = '' THEN 'UnverifiedBasis' WHEN ? = 'complete' THEN 'Pass' WHEN ? = 'incomplete' THEN 'Fail' ELSE 'UnverifiedBasis' END", (row['detail'], row['evidence'], row['perimeter'], row['perimeter'])).fetchone()[0]
    assert actual == production_status == row['status'], row['id']
print(f'Rust perimeter and SQLite agree on {len(rows)} window reveal cases.')
