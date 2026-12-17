import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("retained-registry-source.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select ? and ? and ? and ? and ? and ?", tuple(row[key] for key in ("live", "issuer", "control", "workspace", "overlay", "selection"))).fetchone()[0]
    assert bool(actual) == row["accept"], row
print(f"{len(rows)} retained registry source laws passed")
