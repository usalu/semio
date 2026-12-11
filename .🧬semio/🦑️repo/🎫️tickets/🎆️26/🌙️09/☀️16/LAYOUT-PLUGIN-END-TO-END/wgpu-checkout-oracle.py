import json
import sqlite3
from pathlib import Path

rows = json.loads(Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🚦️frame-demand-and-traces/checkout.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = bool(db.execute("select ? and not ?", (row["waiting"], row["live"])).fetchone()[0])
    assert actual == row["defer"], row["id"]
print(f"{len(rows)} checkout cases passed")
