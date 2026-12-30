import csv
from pathlib import Path
import sqlite3
import subprocess
import sys

owner = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🔁️document-replacement")
fixture = owner / "displaced-write-turns.tsv"
source = (owner / "🦀️.rs").read_text()
assert sum(p.read_text().count("pub fn refuse_displaced_write(") for p in owner.parent.glob("*/🦀️.rs")) == 1
with fixture.open() as stream:
    cases = list(csv.DictReader(stream, delimiter="\t"))
with sqlite3.connect(":memory:") as oracle:
    for case in cases:
        row = oracle.execute(
            "select case cast(:page as integer) when 1 then cast(:presented as integer) and :stage <> 'Retiring' else :stage in ('Worker', 'Publishing') end",
            case,
        ).fetchone()
        assert row == (int(case["eligible"]),), case
start = source.index("fn displaced_write_eligible(")
end = source.index("\n}", start) + len("\n}")
test_start = source.index("#[test]", end)
test_end = source.index("\n}", test_start) + len("\n}")
harness = Path(sys.argv[1]) / "displaced-write-turns.rs"
binary = harness.with_suffix("")
test = source[test_start:test_end].replace('include_str!("displaced-write-turns.tsv")', 'include_str!(' + repr(str(fixture.resolve())).replace("'", '"') + ')')
harness.write_text("#[derive(PartialEq)]\nenum Stage { Worker, Publishing, AwaitingAck, Retiring }\n" + source[start:end] + "\n" + test)
subprocess.run(["rustc", "--edition=2021", "--crate-name", "displaced_write_turns", "--test", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"{len(cases)} displacement cases matched the live Rust method and SQLite")
