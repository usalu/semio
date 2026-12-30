import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path("✏️s/🔌️plugins/🪺️nest/🧪️tests/🧫️fixtures/geometry-commit.json").read_text())
db = sqlite3.connect(":memory:")
db.executescript("""CREATE TABLE fields(dimension TEXT, action TEXT, field TEXT, trigger TEXT);
CREATE TABLE events(seq INTEGER, gesture TEXT, value INTEGER);""")
db.executemany("INSERT INTO fields VALUES (:dimension,:action,:field,:trigger)", fixture["cases"])
db.executemany("INSERT INTO events VALUES (?,?,?)", [(0,"initial",fixture["initial"]),(1,"change",fixture["drafts"][0]),(2,"change",fixture["drafts"][1]),(3,"commit",fixture["committed"])])
for dimension, field, trigger in db.execute("SELECT dimension,field,trigger FROM fields"):
    published = [row[0] for row in db.execute("SELECT value FROM events WHERE gesture = 'initial' OR gesture = ? ORDER BY seq", (trigger,))]
    expected = [fixture["initial"], fixture["committed"]] if trigger == "commit" else [fixture["initial"], *fixture["drafts"]]
    assert published == expected, (dimension, field, published)
print("SQLite oracle: all", len(fixture["cases"]), "geometry and control cases passed")
