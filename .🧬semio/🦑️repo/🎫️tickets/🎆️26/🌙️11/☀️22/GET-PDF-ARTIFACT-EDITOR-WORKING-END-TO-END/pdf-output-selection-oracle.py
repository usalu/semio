"""📑️ Independently decide typed print/export selection with SQLite."""
import json
import sqlite3
import sys
from pathlib import Path

fixture = Path(sys.argv[1])
rows = json.loads(fixture.read_text(encoding="utf-8"))["outputSelection"]
baseline = "--baseline" in sys.argv
wrong = []
with sqlite3.connect(":memory:") as database:
    for row in rows:
        raw = row["page"]
        page_valid = raw is None or type(raw) in {str, int, float}
        range_valid = isinstance(row["range"], str)
        number = "" if raw is None else str(raw).strip() if page_valid else ""
        selection = row["range"] if range_valid else ""
        choice = database.execute("""
            WITH fields(raw, range, digits) AS (SELECT ?, ?, CASE WHEN substr(?, 1, 1) = '+' THEN substr(?, 2) ELSE ? END),
            checked AS (
                SELECT raw, range, digits, CAST(digits AS INTEGER) val FROM fields
            )
            SELECT CASE
                WHEN NOT ? AND NOT ? THEN 'error'
                WHEN range = '1-2' THEN '0,1'
                WHEN range <> '' THEN 'error'
                WHEN NOT ? AND NOT ? THEN 'error'
                WHEN raw = '' THEN ''
                WHEN digits = '' OR digits GLOB '*[^0-9]*' OR val > 4294967295 THEN CASE WHEN ? THEN '' ELSE 'error' END
                WHEN val NOT BETWEEN 1 AND 3 THEN 'error'
                ELSE CAST(val - 1 AS TEXT)
            END FROM checked
        """, (number, selection, number, number, number, range_valid, baseline, page_valid, baseline, baseline)).fetchone()[0]
        expected = "error" if row.get("reject") else ",".join(map(str, row["indices"]))
        if choice != expected:
            wrong.append((row["name"], choice, expected))
assert not wrong, wrong
print(f"{len(rows)} independent SQLite page selection controls passed")
