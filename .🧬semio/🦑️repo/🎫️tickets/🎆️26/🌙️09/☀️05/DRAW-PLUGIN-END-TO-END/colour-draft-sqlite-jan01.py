from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("colour-draft-source.json").read_bytes())
with sqlite3.connect(":memory:") as db:
    for row in cases:
        actual, = db.execute("select case when ? = ? and ? = ? then ? else null end", (row["sourceId"], row["nextId"], row["sourceValue"], row["nextValue"], row["draft"])).fetchone()
        assert actual == row["pick"], row["name"]
print(f"SQLite checked {len(cases)} colour draft cases")

gestures = json.loads(Path(__file__).with_name("colour-gesture-source.json").read_bytes())
with sqlite3.connect(":memory:") as db:
    for row in gestures:
        actual, = db.execute("select ? = ? or ? = ?", (row["next"], row["source"], row["next"], row["preview"])).fetchone()
        assert bool(actual) == row["commit"], row["name"]
print(f"SQLite checked {len(gestures)} colour gesture cases")
