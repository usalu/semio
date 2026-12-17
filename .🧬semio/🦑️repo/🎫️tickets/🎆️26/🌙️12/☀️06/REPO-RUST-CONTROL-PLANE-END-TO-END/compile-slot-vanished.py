"""🧪 Independently evaluate compile-slot eligibility with SQLite prefix selection."""

import json
from pathlib import Path
import sqlite3

cases = json.loads(Path(__file__).with_suffix(".json").read_bytes())
with sqlite3.connect(":memory:") as db:
    db.execute("create table snapshot (name text, evidence)")
    for case in cases:
        db.execute("delete from snapshot")
        db.executemany("insert into snapshot values (?, ?)", case["entries"].items())
        own = case.get("until")
        visible = own is None or db.execute("select 1 from snapshot where name=?", (own,)).fetchone()
        malformed, count = db.execute("""
            select max(typeof(evidence) <> 'integer' and evidence <> 'ENOENT'),
                   max(case when typeof(evidence) = 'integer' then evidence else 0 end)
            from snapshot where (? is null or name < ?)
        """, (own, own)).fetchone()
        blocked = (count or 0) if visible and not malformed else None
        assert blocked == case["blocked"], case["id"]
        eligible = list(range(blocked, case["slots"])) if blocked is not None else []
        assert eligible == case["eligible"], case["id"]
print(len(cases), "compile-slot vectors matched the SQLite prefix model")
