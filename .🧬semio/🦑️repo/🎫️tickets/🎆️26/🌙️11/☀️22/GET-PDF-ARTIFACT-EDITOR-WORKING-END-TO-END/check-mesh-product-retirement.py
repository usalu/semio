"""🧾 Compare the installed mesh decisions with the repository owners in SQLite."""

import json
import sqlite3
import sys
from pathlib import Path


budget_path, fixture_path, node_log = map(Path, sys.argv[1:])
budget = json.loads(budget_path.read_text(encoding="utf-8"))
fixture = fixture_path.read_text(encoding="utf-8")
receipt = next(
    json.loads(line)
    for line in node_log.read_text(encoding="utf-8").splitlines()
    if line.startswith("{")
)
owned = [Path(budget["partitions"][owner]["directory"]).name for owner in ("leases", "products")]
with sqlite3.connect(":memory:") as database:
    rows = database.execute(
        """
        WITH owners AS (
            SELECT value AS name FROM json_each(?)
        ), images AS (
            SELECT value ->> 'name' AS name, value ->> 'mounted' AS mounted
            FROM json_each(?, '$.images')
        )
        SELECT images.name, owners.name IS NOT NULL AS retained,
               images.mounted AND owners.name IS NULL AS detached
        FROM images LEFT JOIN owners ON images.name = owners.name
        ORDER BY images.name
        """,
        (json.dumps(owned), fixture),
    )
    expected = [
        {"name": name, "state": "held" if retained else "removed",
         "backing": bool(retained), "detached": bool(detached)}
        for name, retained, detached in rows
    ]

assert expected == receipt["images"], (expected, receipt["images"])
print(json.dumps({"sqlite": sqlite3.sqlite_version, "images": expected}))
