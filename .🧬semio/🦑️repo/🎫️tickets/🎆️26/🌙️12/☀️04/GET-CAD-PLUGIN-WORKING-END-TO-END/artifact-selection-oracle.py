"""🔎️ Resolve the selected Artifact row from neutral CAD records using SQLite."""

import json
from pathlib import Path
import sqlite3
import sys


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE artifact_entry (id TEXT PRIMARY KEY, category TEXT, name TEXT)")
    for collection, category, name in (("layers", "layer", "name"), ("planes", "plane", "label")):
        db.executemany("INSERT INTO artifact_entry VALUES (?, ?, ?)", [
            (row["id"], category, row[name]) for row in fixture[collection]
        ])
    for case in fixture["cases"]:
        actual = [row[0] for row in db.execute(
            """SELECT 'cad-' || artifact_entry.category || ':' || artifact_entry.id
               FROM json_each(?) AS selection
               JOIN artifact_entry ON artifact_entry.id = selection.value
               WHERE selection.key = 0""",
            (json.dumps(case["nodeIds"]),),
        )]
        assert actual == case["selectedRows"], (case, actual)
print(f'{len(fixture["cases"])} Artifact selection cases passed the SQLite oracle')
