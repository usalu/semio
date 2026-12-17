"""Verify the neutral dedicated opening cases independently using SQLite."""

import json
import sqlite3
import sys
from pathlib import Path

with sqlite3.connect(":memory:") as database:
    for row in json.loads(Path(sys.argv[1]).read_text()):
        observed = database.execute(
            """WITH policy(dedicated) AS (SELECT :platform = 'darwin' AND :partition = 'rust' AND :selected)
               SELECT CASE WHEN NOT dedicated THEN 'create' WHEN :published THEN 'existing' ELSE 'none' END,
                      NOT dedicated OR :published,
                      dedicated AND :published AND NOT :active,
                      NOT dedicated,
                      NOT dedicated OR (:published AND :active)
               FROM policy""",
            row,
        ).fetchone()
        assert observed == tuple(row[key] for key in ("route", "leaseOpen", "leaseClose", "parentCreated", "accepted")), row["id"]
