"""🔬️ Independent relational check of original request retirement before dispatch."""
import json
import sqlite3
import sys
from pathlib import Path

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.execute("create table incoming (seq integer, frame text, request integer)")
for case in cases:
    db.execute("delete from incoming")
    db.executemany("insert into incoming values (?, ?, ?)", (
        (seq, frame, request)
        for seq, (frame, request) in enumerate(zip(case["frames"], case["ids"]))
    ))
    active = case["active"]
    closing_event = db.execute(
        "select frame from incoming where request = ? and frame in ('cancel','bad-read','open') order by seq limit 1", (active,)
    ).fetchone()
    assert (active or 0) == case["remaining"], case["name"]
    assert bool(closing_event) == case["cancelled"], case["name"]
    assert bool(closing_event and closing_event[0] != "cancel") == case["retirement_error"], case["name"]
    replies = db.execute(
        "select request,case when request = ? then 'closed' else 'invalid' end from incoming where frame = 'cancel' and (? is null or request != ?) order by seq",
        (case["settled"], active, active),
    )
    assert [{"request": request, "kind": kind} for request, kind in replies] == case["replies"], case["name"]
print(f"SQLite agrees on {len(cases)} original retirement dispatch cases.")
