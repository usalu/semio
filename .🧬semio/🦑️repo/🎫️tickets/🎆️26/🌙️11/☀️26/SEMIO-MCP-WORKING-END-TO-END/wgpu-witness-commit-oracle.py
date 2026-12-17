#!/usr/bin/env python3
"""⚖️ Check the neutral witness checkpoints with independent SQLite equality."""
import json
from pathlib import Path
import sqlite3

rows = json.loads(Path(__file__).with_name("wgpu-witness-commit-cases.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    expected = row["expected"]
    assert len(expected) == 4 and all(isinstance(value, int) and value > 0 for value in expected)
    matches = []
    for phase in ("admission", "redecode", "commit"):
        actual = row[phase]
        assert len(actual) == 4
        matches.append(bool(db.execute("select ? = ? and ? = ? and ? = ? and ? = ?", tuple(value for pair in zip(expected, actual) for value in pair)).fetchone()[0]))
    assert all(matches) == row["allow"], row["name"]
print(f"{len(rows)} witness checkpoint vectors passed")
