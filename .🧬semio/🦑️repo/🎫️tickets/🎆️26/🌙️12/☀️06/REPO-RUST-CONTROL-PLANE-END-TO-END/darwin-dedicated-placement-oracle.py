"""Verify exact compiler volume placement with an independent SQLite join."""

import json
import sqlite3
import sys
from pathlib import Path

with sqlite3.connect(":memory:") as database:
    for row in json.loads(Path(sys.argv[1]).read_text()):
        (state,) = database.execute(
            """WITH declared(device, inode) AS (VALUES (:selectedDevice, :selectedInode)),
                    kernel(device, inode) AS (VALUES (:mountedDevice, :mountedInode)),
                    exact AS (SELECT device FROM declared NATURAL JOIN kernel)
               SELECT CASE WHEN NOT :apfs THEN 'unsupported'
                           WHEN EXISTS (SELECT 1 FROM exact WHERE device = :targetDevice
                                        AND device != :parentDevice) THEN 'accepted'
                           ELSE 'changed' END""",
            row,
        ).fetchone()
        assert state == row["expected"], row["id"]
