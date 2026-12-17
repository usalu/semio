import json
import sqlite3
import sys
from pathlib import Path

surfaces = json.loads(Path(sys.argv[1]).read_text())["surfaces"]
assert len(surfaces) == 2

with sqlite3.connect(":memory:") as connection:
    connection.execute("CREATE TABLE surface(id TEXT PRIMARY KEY, entry INTEGER, queued INTEGER)")
    connection.executemany(
        "INSERT INTO surface VALUES(?, ?, ?)",
        ((surface, index, int(index == 0)) for index, surface in enumerate(surfaces)),
    )
    retired = []
    for _ in surfaces:
        row = connection.execute(
            "DELETE FROM surface WHERE id = "
            "(SELECT id FROM surface ORDER BY queued DESC, entry LIMIT 1) RETURNING id"
        ).fetchone()
        assert row
        retired.append(row[0])
    active, queued = connection.execute(
        "SELECT count(*), coalesce(sum(queued), 0) FROM surface"
    ).fetchone()
    assert retired == surfaces and (active, queued) == (0, 0)
    print(json.dumps({"retired": retired, "active": active, "queued": queued}))
