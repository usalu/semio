#!/usr/bin/env python3
"""🔭️ Compare the typed native result field order against SQLite."""
import json
import sqlite3
import sys
from pathlib import Path


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as database:
    for row in fixture["typedCases"]:
        (keys,) = database.execute(
            """SELECT json_group_array(key) FROM (
                SELECT 'callSucceeded' AS key
                UNION ALL SELECT 'outputPresent' WHERE NOT ?1
                UNION ALL SELECT 'outcome' WHERE ?1 OR ?2
            )""",
            (row["callSucceeded"], row["outputPresent"]),
        ).fetchone()
        assert json.loads(keys) == row["expectedKeys"], row
        print(keys)
