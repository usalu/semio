import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_name("registry-recheck-laws.json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select ? and ? and ? and ? != 'none' and ?", (row["live"], row["authorized"], row["covered"], row["receipt"], row["holds"])).fetchone()[0]
    assert bool(actual) == row["accept"], row
print(f"{len(rows)} registry recheck laws passed")
