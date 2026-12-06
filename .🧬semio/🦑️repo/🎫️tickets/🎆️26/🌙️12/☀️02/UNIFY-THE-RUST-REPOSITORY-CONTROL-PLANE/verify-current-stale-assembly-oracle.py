"""🧾 Audits the current assembly observation scope with SQLite."""
from pathlib import Path
import json
import sqlite3
import sys

rows=json.loads(Path(sys.argv[1]).read_bytes())
with sqlite3.connect(":memory:") as sql:
    for row in rows:
        accepted,=sql.execute("SELECT NOT ? OR ? IN ('whole-stdout', 'project-stdout') OR ?",(row["stale"],row["output"],row.get("heldPublication",False))).fetchone()
        assert bool(accepted) == row["accept"],row
print(json.dumps({"vectors":len(rows)}))
