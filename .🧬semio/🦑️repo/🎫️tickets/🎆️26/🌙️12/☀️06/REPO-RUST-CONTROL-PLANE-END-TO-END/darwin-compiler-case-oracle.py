"""Verify the portable Darwin volume-case reply vectors independently in SQLite."""

import json
import sqlite3
import sys
from pathlib import Path

with sqlite3.connect(":memory:") as database:
    for item in json.loads(Path(sys.argv[1]).read_text()):
        (state,) = database.execute(
            """SELECT CASE WHEN :replyBytes != 36 OR :declaredBytes != 36 THEN 'invalid'
                           WHEN (:valid & 256) = 0 THEN 'unsupported'
                           WHEN (:format & 256) = 0 THEN 'insensitive'
                           ELSE 'sensitive' END""",
            item,
        ).fetchone()
        assert state == item["result"], item["id"]
