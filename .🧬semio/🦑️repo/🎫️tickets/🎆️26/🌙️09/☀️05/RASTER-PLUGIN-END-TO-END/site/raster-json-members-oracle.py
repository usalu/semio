"""🧭️ Checks the shared member projections against SQLite's JSON object iterator."""

import json
from pathlib import Path
import sqlite3
import sys

with Path(sys.argv[1]).open(encoding="utf-8") as source, sqlite3.connect(":memory:") as db:
    cases = json.load(source)
    for case in cases:
        payload = json.dumps(case["value"], ensure_ascii=False)
        kind, = db.execute("SELECT json_type(?)", (payload,)).fetchone()
        actual = None if kind != "object" else [list(member) for member in db.execute("SELECT key, value FROM json_each(?) ORDER BY id", (payload,))]
        assert actual == case["members"], case
    print(f"{len(cases)} captured JSON member cases matched SQLite")
