"""🧮 Check window-specific row and column routing with SQLite."""
import json
import sqlite3
import sys
from pathlib import Path

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
projection = fixture["columnProjection"]
database = sqlite3.connect(":memory:")
database.execute("CREATE TABLE viewport (body, window_id, axis, offset, rows)")
database.executemany("INSERT INTO viewport VALUES ('body', ?, ?, ?, ?)", [
    (None, "column", fixture["columnOffset"], fixture["columnCount"]),
    (projection["window"], "column", projection["offset"], projection["rows"]),
    (None, "row", fixture["rowOffset"], fixture["rowCount"]),
    (projection["window"], "row", projection["rowOffset"], projection["rowCount"]),
])
for case in projection["cases"]:
    for axis, default in [("column", (0, 8)), ("row", (0, 0))]:
        selected = database.execute("""
            SELECT offset, rows FROM viewport
            WHERE axis = :axis AND body = :body AND (window_id = :window OR window_id IS NULL)
            ORDER BY window_id IS NOT NULL DESC LIMIT 1
            """, {**case, "axis": axis}).fetchone() or default
        if axis == "column":
            assert list(selected) == case["expected"], case
        else:
            assert selected[0] == case["expectedRowOffset"], case
print(f'{2 * len(projection["cases"])} SQLite viewport scope cases passed')
