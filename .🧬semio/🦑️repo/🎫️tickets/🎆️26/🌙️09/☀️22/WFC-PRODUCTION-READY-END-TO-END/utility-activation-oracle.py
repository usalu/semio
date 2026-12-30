"""Cross-check the keyboard and pointer utility fixtures using SQLite."""
import json
import sqlite3
import sys
from pathlib import Path

base = Path(sys.argv[1])
db = sqlite3.connect(":memory:")
queries = {
    "activation.json": ("select case when :requested = '' then null when :select or :requested != :active or :active is null then :requested else null end", "next"),
    "release.json": ("select :sameShell and :owner = :answer and :before", "stale"),
    "ownership.json": ("select :owner", "expected"),
}
cases = 0
for name, (query, expected) in queries.items():
    for row in json.loads((base / name).read_text()):
        assert db.execute(query, row).fetchone()[0] == row[expected], (name, row)
        cases += 1
print(f"SQLite agreed on {cases} window ownership and utility activation cases.")
