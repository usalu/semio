"""Compare portable reinstall planning vectors with the independent SQLite decision."""

import json
import sqlite3
import sys
from pathlib import Path

vectors = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for row in vectors:
        actual = database.execute(
            """SELECT
                NOT (held OR settled OR cancellation = 'before'),
                NOT (held OR settled OR cancellation != 'none'),
                CASE WHEN cancellation = 'none' THEN 'installed' ELSE 'cancelled' END
               FROM (SELECT :held held, :settled settled, :cancel cancellation)""",
            row,
        ).fetchone()
        assert actual == (row["snapshots"], row["installs"], row["outcome"]), row["case"]
