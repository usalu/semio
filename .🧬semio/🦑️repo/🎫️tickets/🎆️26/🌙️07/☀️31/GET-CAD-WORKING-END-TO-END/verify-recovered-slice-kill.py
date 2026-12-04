"""🧮 Independently classify killed-worker fixtures under recovered host pressure."""
import json
from pathlib import Path
import sqlite3
import sys

rows = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for row in rows:
        result, = db.execute(
            "select case when ?1 > ?2 and ?2 > 0 then json_array('cut') else json_array() end",
            (row["peak"], row["grant"]),
        ).fetchone()
        assert json.loads(result) == row["decisions"], row["id"]
print(f"SQLite confirms all {len(rows)} recovered-host decisions")
