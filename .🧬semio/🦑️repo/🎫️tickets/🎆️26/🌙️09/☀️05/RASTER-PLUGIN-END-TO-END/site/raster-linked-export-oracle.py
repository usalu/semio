from csv import DictReader
from pathlib import Path
import sqlite3
import sys

fixture = Path(sys.argv[1])
with fixture.open() as stream:
    cases = list(DictReader(stream))
with sqlite3.connect(":memory:") as db:
    for case in cases:
        state = tuple(int(case[key]) for key in ("pending", "marked", "identity", "drained"))
        (action,) = db.execute(
            "SELECT CASE WHEN ?4 THEN 'close' WHEN ?3 THEN 'drain' "
            "WHEN ?2 THEN 'capture' WHEN ?1 THEN 'mark' ELSE 'close' END",
            state,
        ).fetchone()
        assert action == case["expected"], case["id"]
        (body_is_valid,) = db.execute("SELECT ? BETWEEN 1 AND 32 * 1024 * 1024", (int(case["bytes"]),)).fetchone()
        assert bool(body_is_valid) == (case["id"] in {"completed_before_cancel", "limit"}), case["id"]
print(f"{len(cases)} linked export rows agree with SQLite")
