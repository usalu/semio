import json
import sqlite3
import sys
from pathlib import Path

vectors = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE turn(sequence INTEGER, failure TEXT)")
    db.executemany("INSERT INTO turn VALUES (?, ?)", enumerate(row["failure"] for row in vectors))
    rows = db.execute("""
        SELECT failure, (failure != 'open') AND failure NOT IN ('write', 'flush', 'rename', '')
        FROM turn
        ORDER BY sequence
    """)
    print(json.dumps([{"failure": failure, "temp": bool(temp)} for failure, temp in rows]))
