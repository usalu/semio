"""♻️ Checks neutral retirement receipts against SQLite comparisons."""

import csv
from pathlib import Path
import sqlite3
import sys

with Path(sys.argv[1]).open(newline="", encoding="utf-8") as source, sqlite3.connect(":memory:") as db:
    count = 0
    for row in csv.DictReader(source):
        before, after = (row[name].zfill(39) for name in ("before", "after"))
        progress = [int(row[name]) for name in ("items", "bytes", "capacity", "released", "lease")]
        actual, = db.execute("SELECT ?1 OR ?2 OR ?3 OR ?4 OR ?5 OR ?7 COLLATE BINARY > ?6", (*progress, before, after)).fetchone()
        assert actual == int(row["advance"]), row
        count += 1
assert count
print(f"{count} retirement receipt cases matched SQLite")
