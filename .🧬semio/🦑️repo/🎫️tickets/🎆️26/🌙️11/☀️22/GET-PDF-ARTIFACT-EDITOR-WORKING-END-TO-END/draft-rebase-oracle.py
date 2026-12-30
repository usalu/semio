import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("draft-rebase-cases.json").read_text())["cases"]
db = sqlite3.connect(":memory:")
for row in cases:
    result = db.execute(
        """select case when :draft = :published then 'discard'
           when :base = :published or (:acknowledged and :pending = :published)
           then 'restore' else 'conflict' end""", row
    ).fetchone()[0]
    assert result == row["desired"], row["id"]
print(f"SQLite desired-outcome oracle: {len(cases)} cases passed")
