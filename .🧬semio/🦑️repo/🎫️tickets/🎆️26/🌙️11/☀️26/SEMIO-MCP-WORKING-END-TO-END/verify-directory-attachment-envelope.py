#!/usr/bin/env python3
"""🔎️ Check published directory envelope cases with SQLite."""
import json
import sqlite3
import sys
from pathlib import Path


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
filesystem = fixture["filesystemBytes"]
ceiling = fixture["maximumPhysicalBytes"]
unit = 1024 * 1024
observations = {
    "published-envelope": (ceiling, ceiling),
    "published-envelope-mismatch": (ceiling, ceiling + 1),
    "published-envelope-underfunded": (filesystem, filesystem),
}

with sqlite3.connect(":memory:") as database:
    for row in fixture["rows"]:
        if row["case"] not in observations:
            continue
        anchor, receipt = observations[row["case"]]
        (status,) = database.execute(
            """SELECT CASE WHEN ?1 = ?2 AND ?3 % ?4 = 0 AND ?3 + ?4 <= ?1
                         THEN 'current' ELSE 'invalid' END""",
            (anchor, receipt, filesystem, unit),
        ).fetchone()
        assert status == row["expected"], row["case"]
        print(f"{row['case']}: {status}")
