import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("browser-archive-fencing.json").read_text(encoding="utf-8"))
db = sqlite3.connect(":memory:")
db.executescript(
    "create table claim (tab text primary key, epoch integer);"
    "create table head (revision integer primary key, body text not null);"
    "create table cursor (tab text primary key, revision integer not null);"
)
for tab, step, expected, body in fixture["steps"]:
    current = db.execute("select revision,body from head order by revision desc limit 1").fetchone()
    revision = current[0] if current else 0
    known = db.execute("select revision from cursor where tab=?", [tab]).fetchone()
    if step == "claim":
        observed = db.execute("select coalesce(max(epoch),0)+1 from claim").fetchone()[0]
        db.execute("insert or replace into claim values (?,?)", [tab, observed])
    elif step == "read":
        observed = 200 if current else 204
        assert (current[1] if current else "") == body
        db.execute("insert or replace into cursor values (?,?)", [tab, revision])
    else:
        can_write = db.execute("select exists(select 1 from claim where tab=? and epoch=(select max(epoch) from claim))", [tab]).fetchone()[0]
        if not can_write:
            observed = 423
        elif (known[0] if known else 0) != revision:
            observed = 409
        else:
            observed = 200
            if current is None or current[1] != body:
                revision += 1
                db.execute("insert into head values (?,?)", [revision, body])
            db.execute("insert or replace into cursor values (?,?)", [tab, revision])
    assert observed == expected, (tab, step, body, observed, expected)
assert [row[0] for row in db.execute("select body from head order by revision")] == fixture["history"]
print(f"{len(fixture['steps'])} archive fencing steps matched SQLite")
