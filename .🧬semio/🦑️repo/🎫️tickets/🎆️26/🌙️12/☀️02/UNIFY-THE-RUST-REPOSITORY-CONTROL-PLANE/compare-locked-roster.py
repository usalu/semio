"""🔬 Compare queue visibility and grant ownership with an independent SQLite join."""
from pathlib import Path
import json
import sqlite3

base = next(Path("🧰️framework").glob("*/🏃️process/*/🌡️host-capacity/🎫️gate/🧪️tests"))
data = json.loads((base / "transitions.json").read_bytes())
cases = json.loads((base / "roster.json").read_bytes())
for case in cases:
    state = case["state"]
    with sqlite3.connect(":memory:") as sql:
        sql.executescript("create table waiter(id text unique, pid integer); create table held(id text primary key, pid integer);")
        key = data["grant"]["id"]
        pid = data["grant"]["pid"]
        try:
            if state in {"wrong-name", "bad-format", "cancelled"}:
                raise ValueError(state)
            if state not in {"empty", "admitted"}:
                sql.execute("insert into waiter values(?,?)", (key,pid))
            if state == "duplicate-id":
                sql.execute("insert into waiter values(?,?)", (key,pid))
            if state in {"admitted", "published", "other-waiter"}:
                sql.execute("insert into held values(?,?)", (key,321 if state == "other-waiter" else pid))
            if sql.execute("select 1 from waiter join held using(id) where waiter.pid != held.pid").fetchone():
                raise ValueError("owner mismatch")
            visible = sql.execute("select count(*) from waiter left join held using(id) where held.id is null").fetchone()[0]
            grants = sql.execute("select count(*) from held").fetchone()[0]
            assert (grants,visible) == (case["grants"],case["waiters"])
        except (sqlite3.IntegrityError, ValueError):
            assert case.get("error"), case
print(f"{len(cases)} roster states matched")
