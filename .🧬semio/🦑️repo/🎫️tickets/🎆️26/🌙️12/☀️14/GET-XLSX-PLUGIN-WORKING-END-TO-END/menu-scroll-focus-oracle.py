import json
import sqlite3
import sys
from pathlib import Path

rows = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
for row in rows:
    position, = db.execute(
        """select ?1 + case when ?2 = 0 then 0 when ?3 < 0 then ?3
          when ?4 > 100 then ?4 - 100 else 0 end""",
        (row["initial"], row["inside"], row["start"], row["end"]),
    ).fetchone()
    assert position == row["expected"], row["name"]
print(f"SQLite agreed on all {len(rows)} menu scroll target cases")
