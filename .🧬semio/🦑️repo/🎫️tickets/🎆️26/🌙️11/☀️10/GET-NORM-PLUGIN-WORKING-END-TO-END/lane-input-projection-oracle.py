import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("lane-input-projection.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select ? and ? and ? and ?", (row["lane"], row["selection"], row["registry"], row["configuration"])).fetchone()[0]
    assert bool(actual) == row["accept"], row
print(f"{len(rows)} lane input projection laws passed")
