from pathlib import Path
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️range-cache/fixture.tsv"
rows = []
for line in fixture.read_text().splitlines():
    row, col, kind, value = line.split("\t")
    rows.append((int(row), int(col), kind, value))
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE cells (row INTEGER, col INTEGER, kind TEXT, value TEXT, PRIMARY KEY (row, col))")
db.executemany("INSERT INTO cells VALUES (?, ?, ?, ?)", reversed(rows))
actual = db.execute("SELECT row, col, kind, value FROM cells ORDER BY row, col").fetchall()
assert actual == rows
assert db.execute("SELECT kind, value FROM cells WHERE row=2 AND col=4").fetchone() == ("empty", "")
assert db.execute("SELECT kind, value FROM cells WHERE row=2 AND col=5").fetchone() == ("string", "")
assert db.execute("SELECT kind, value FROM cells WHERE row=3 AND col=3").fetchone() == ("error", "#DIV/0!")
print("SQLite independent ordering and value-kind witness passed:", len(rows), "cells")
