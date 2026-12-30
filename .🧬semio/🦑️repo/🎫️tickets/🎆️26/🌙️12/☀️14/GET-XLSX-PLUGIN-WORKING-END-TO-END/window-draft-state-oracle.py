import json
import sqlite3
import sys
from pathlib import Path

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["draftIdentity"]
db = sqlite3.connect(":memory:")
for case in cases:
    retained, = db.execute(
        "select ?1 is ?2 and ?3 is ?4",
        (case["before"], case["after"], case.get("wasRunning", False), case.get("running", False)),
    ).fetchone()
    assert bool(retained) == case["keepsDraft"], case
print(f"SQLite agreed on all {len(cases)} window draft identities")
