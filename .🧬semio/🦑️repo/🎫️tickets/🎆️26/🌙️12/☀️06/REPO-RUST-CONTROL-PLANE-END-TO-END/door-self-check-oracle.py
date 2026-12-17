"""Validate the neutral door check trace using SQLite's ordered window functions."""
from pathlib import Path
import json
import sqlite3
import sys

with sqlite3.connect(":memory:") as db:
    for row in json.loads(Path(sys.argv[1]).read_text()):
        query = """
        WITH commands AS (
            SELECT id, name, name = json_extract(?1,'$.failure') AS bad
            FROM (SELECT 1 AS id, 'leases' AS name UNION ALL SELECT 2, 'capacity')
        ), active AS (
            SELECT *, COALESCE(SUM(bad) OVER
                (ORDER BY id ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING), 0) AS previous_failures
            FROM commands
            WHERE json_extract(?1,'$.role') = 'door' AND NOT json_extract(?1,'$.cancelled')
        ), trace AS (
            SELECT 0 AS tick, 'canary' AS event WHERE NOT json_extract(?1,'$.cancelled')
            UNION ALL SELECT id*2-1, 'start:' || name FROM active WHERE previous_failures = 0
            UNION ALL SELECT id*2, 'end:' || name FROM active WHERE previous_failures = 0
        )
        SELECT event FROM trace ORDER BY tick
        """
        trace = [event for event, in db.execute(query, (json.dumps(row),))]
        assert trace == row["trace"], row["name"]
        print(row["name"], "ok")
