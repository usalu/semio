"""🔒 Compare the current native reader's terminal admission with SQLite."""

import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗂️queries")
source = (root / "🦀️.rs").read_text()
decision = re.search(r"^fn sole_current_reader\([^\n]*\n[^\n]*\n}", source, re.M)[0]
assert source.index("let sole_reader = sole_current_reader(") < source.index("if !sole_reader { return None; }")
assert 'mark("graph.native-current.declined", Some("Admission"))' in source
assert "sole_reader.then_some(1)" in source
rows = json.loads((root / "🧪️tests/🧫️fixtures/current-reader.json").read_bytes())

with sqlite3.connect(":memory:") as database:
    for row in rows:
        expected, = database.execute("SELECT ? <> 'graph' OR NOT ?", (row["operation"], row["report"])).fetchone()
        assert bool(expected) == row["nativeOnly"], row

def literal(value):
    return str(value).lower()

checks = "\n".join("assert_eq!(sole_current_reader(" +
                   ",".join(literal(row[key]) for key in ("catalogue", "project", "report")) +
                   f'),{literal(row["nativeOnly"])});' for row in rows)
with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated", prefix="q") as scratch:
    program = Path(scratch) / "route"
    subprocess.run([sys.argv[1], "--edition=2021", "-", "-o", program],
                   input=decision + "\nfn main(){\n" + checks + "\n}\n", text=True, check=True)
    subprocess.run([program], check=True)
print(f"Native admission and SQLite agree on {len(rows)} current query ownership cases")
