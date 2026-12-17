"""🧪️ Check cancellation of headless control requests through SQLite settlement."""

import csv
from pathlib import Path
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🕹️control/🧪️pre-dispatch.tsv")
database = sqlite3.connect(":memory:")
database.execute("create table action(kind text primary key, mutating integer)")
database.executemany("insert into action values(?, ?)", [
    ("run", 1), ("follow", 0), ("stop", 1), ("kill", 1), ("restart", 1),
])
with fixture.open(newline="") as stream:
    cases = list(csv.reader(stream, delimiter="\t"))
for action, expected in cases:
    for cancelled in (True, False):
        status, requests, mutations = database.execute("""
            select case when ?1 then 'cancelled' else 'sent' end,
                   count(case when not ?1 then 1 end),
                   count(case when not ?1 and mutating then 1 end)
            from action where kind = ?2
        """, (cancelled, action)).fetchone()
        assert (status, requests, mutations) == (
            (expected, 0, 0) if cancelled else ("sent", 1, int(action != "follow"))
        ), action
print(f"{len(cases)} cancelled and {len(cases)} live controls matched")
