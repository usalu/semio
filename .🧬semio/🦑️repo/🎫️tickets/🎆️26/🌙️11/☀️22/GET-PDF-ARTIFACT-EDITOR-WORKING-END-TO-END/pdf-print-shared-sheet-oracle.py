"""📐️ Count full sheet placements for the neutral print cases with SQLite."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("pdf-print-shared-sheet-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE selections (ordinal INTEGER, page INTEGER)")
    for test in cases:
        db.execute("DELETE FROM selections")
        count = test["count"]
        selected = test["chosen"] or list(range(count))
        db.executemany("INSERT INTO selections VALUES (?, ?)", enumerate(selected))
        attempts, rendered = db.execute("""
            WITH first_invalid AS (
                SELECT min(ordinal) AS bad FROM selections WHERE page >= ?
            )
            SELECT count(*), coalesce(sum(page < ?), 0)
            FROM selections, first_invalid WHERE bad IS NULL OR ordinal <= bad
        """, (count, count)).fetchone()
        assert (rendered, attempts * count, count) == (test["renders"], test["oldPlacements"], test["newPlacements"]), test
print(f"{len(cases)} independent SQLite print layout controls passed")
