"""Check the signed-headroom ordering and all-root requirement independently with SQLite."""
import json
from pathlib import Path
import sqlite3
import sys

with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE volumes (rank INTEGER PRIMARY KEY, name TEXT, free INTEGER, floor INTEGER)")
    for case in json.loads(Path(sys.argv[1]).read_text()):
        db.execute("DELETE FROM volumes")
        db.executemany("INSERT INTO volumes VALUES (?, ?, ?, ?)", [
            (rank, name, facts[1], facts[2])
            for rank, (name, facts) in enumerate(zip(("cas", "workspace", "machine"), case["volumes"]))
            if facts is not None
        ])
        result = db.execute("""
            SELECT name FROM volumes
            WHERE (SELECT count(*) FROM volumes) = 3
            ORDER BY free - floor, rank LIMIT 1
        """).fetchone()
        assert (result[0] if result else None) == case["selected"], case["name"]
        print(case["name"], "ok")
