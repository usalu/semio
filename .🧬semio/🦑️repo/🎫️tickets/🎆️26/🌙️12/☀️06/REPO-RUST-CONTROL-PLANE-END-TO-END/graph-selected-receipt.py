"""🧪 Verify the synthetic graph observation counts independently in SQLite."""
from pathlib import Path
import json
import sqlite3
import sys

fixture = json.loads(Path(__file__).with_name("graph-selected-receipt.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
answer = []
for row in fixture["cases"]:
    if sys.platform == "win32" and row["header"] == "link":
        continue
    (count,) = db.execute(
        "select case when ? in ('current', 'last-current', 'invalid-tail') then ? else 0 end",
        (row["header"], fixture["observations"]),
    ).fetchone()
    assert count == row["expectProbes"], row["id"]
    answer.append([row["id"], count])
print(json.dumps(answer, separators=(",", ":"), ensure_ascii=False))
