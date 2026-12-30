import json
import sqlite3
import sys
from pathlib import Path

rows = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
for row in rows:
    declaration, receipt, intent, task = (row[key] for key in ["declaration", "receipt", "intent", "task"])
    expected = db.execute(
        """select ?1 = ?2 and ?3 = 'release' and ?4 = 'release'
              and length(?5) = 64 and ?5 not glob '*[^0-9a-f]*'
              and ?5 = ?6 and ?2 = ?7 and ?8 = ?9""",
        (task["id"], declaration["producer"], task["configuration"], intent["mode"],
         intent["graph"], receipt["graph"], receipt["producer"], declaration["outputs"][0]["owner"],
         receipt["artifacts"][0]["owner"]),
    ).fetchone()[0]
    db.execute("drop table if exists files")
    db.execute("create table files (path text primary key)")
    names = [entry["path"] for entry in receipt["artifacts"][0]["files"]]
    try:
        db.executemany("insert into files values (?)", [(name,) for name in names])
    except sqlite3.IntegrityError:
        expected = 0
    expected = (expected and ".semio-artifact.json" in names
                and all(part not in ("", ".", "..") for name in names for part in name.split("/")))
    assert bool(expected) == row["accepted"], row["id"]
print(f"SQLite agreed on all {len(rows)} Flow generation and receipt cases")
