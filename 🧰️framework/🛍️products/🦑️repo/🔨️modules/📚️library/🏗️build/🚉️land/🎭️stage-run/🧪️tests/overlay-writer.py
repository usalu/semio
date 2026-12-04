"""🔒 Compare stage writer ownership with independent SQLite exclusive transactions."""
import json
from pathlib import Path
import sqlite3
import sys

rows = json.loads(Path(sys.argv[1]).read_text())
writers = {}
results = []
for action, name, _ in rows:
    db = writers.setdefault(name, None)
    if db is None:
        db = writers[name] = sqlite3.connect(sys.argv[2], timeout=0)
    try:
        if action == "take":
            db.execute("BEGIN EXCLUSIVE")
        else:
            db.rollback()
        results.append(True)
    except sqlite3.OperationalError:
        results.append(False)
print(json.dumps(results))
