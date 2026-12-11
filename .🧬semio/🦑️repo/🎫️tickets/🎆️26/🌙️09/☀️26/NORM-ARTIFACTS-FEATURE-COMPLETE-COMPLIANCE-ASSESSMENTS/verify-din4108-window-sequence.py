import csv
import pathlib
import sqlite3
import subprocess
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
fixture = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/**/🪟️window/sequence.tsv'))
connection = sqlite3.connect(':memory:')
with fixture.open(encoding='utf-8', newline='') as source:
    rows = list(csv.DictReader(source, delimiter='\t'))
production = fixture.with_name("🦀️.rs").read_text(encoding="utf-8")
rule = production[production.index("fn sequence_status("):production.index("\n/// 🪟️ Assessment")]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din4108-window-sequence.rs"
binary = source.with_suffix(".exe")
source.write_text(rule + r'''
use std::io::{self, BufRead};
#[derive(Debug)]
enum CheckStatus { Pass, Fail, UnverifiedBasis }
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let fields: Vec<_> = line.split('\t').collect();
        println!("{:?}", sequence_status(fields[0], fields[1], fields[2]));
    }
}
''', encoding="utf-8")
compiler = sys.argv[1:] or ["repo", "tools", "exec", "--light", "rustc", "--"]
subprocess.run(compiler + ["--edition", "2024", str(source), "-o", str(binary)], check=True, cwd=root)
inputs = "".join("\t".join(row[key] for key in ("detail", "evidence", "sequence")) + "\n" for row in rows)
statuses = subprocess.check_output([binary], text=True, input=inputs).splitlines()
for row, production_status in zip(rows, statuses, strict=True):
    actual = connection.execute("SELECT CASE WHEN trim(?) = '' OR trim(?) = '' THEN 'UnverifiedBasis' WHEN ? = 'before' THEN 'Pass' WHEN ? = 'after' THEN 'Fail' ELSE 'UnverifiedBasis' END", (row['detail'], row['evidence'], row['sequence'], row['sequence'])).fetchone()[0]
    assert actual == production_status == row['status'], row['id']
print(f'Rust sequence and SQLite agree on {len(rows)} window reveal cases.')
