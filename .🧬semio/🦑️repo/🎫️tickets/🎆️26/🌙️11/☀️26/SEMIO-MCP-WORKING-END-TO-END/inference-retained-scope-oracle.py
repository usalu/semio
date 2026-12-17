"""🧪 Independently check the retained guest read contract with SQLite."""
import json
import sqlite3
from pathlib import Path
import sys

cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    database.execute("CREATE TABLE result(workspace TEXT, plugin TEXT, declaration TEXT, stamp TEXT, generation INTEGER)")
    database.execute("INSERT INTO result VALUES (?, ?, ?, ?, ?)", ("same", "gis", "gis-v1", "sha-a", 4))
    for row in cases:
        found, = database.execute(
            "SELECT EXISTS(SELECT 1 FROM result WHERE workspace=? AND plugin=? AND declaration=? AND stamp=? AND generation=?)",
            (row["scope"], row["plugin"], row["authority"], row["stamp"], row["generation"]),
        ).fetchone()
        assert bool(found) == row["present"], row
print(f"Verified {len(cases)} retained inference ownership cases")

bindings = json.loads(Path(sys.argv[2]).read_text())
with sqlite3.connect(":memory:") as database:
    for row in bindings:
        retained, = database.execute(
            "SELECT CASE WHEN ? = 'artifact-pack-base64' AND json_type(?, '$.payload.snapshot') IS NOT NULL THEN 0 ELSE 1 END",
            (row["encoding"], json.dumps(row["arguments"])),
        ).fetchone()
        assert bool(retained) == row["retain"], row
print(f"Verified {len(bindings)} inference input binding cases")
