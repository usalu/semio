"""🧮 Check host accounting using an independent SQLite grouping and the captured real ledger."""
from pathlib import Path
import json
import sqlite3
import sys

ticket=Path(__file__).parent
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
module=root/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
fixture=json.loads((module/"🧪️tests/👁️observed-tree/🔣️.json").read_bytes())
db=sqlite3.connect(":memory:")
db.execute("create table readings (scope text, memory integer, booking integer)")


def totals(rows):
    db.execute("delete from readings")
    db.executemany("insert into readings values(?,?,?)",rows)
    return db.execute("""
        with charge as (
            select max(memory) as resident, sum(booking) as booked
            from readings group by ifnull(scope, rowid)
        )
        select sum(resident),sum(max(resident,booked)),sum(max(booked-resident,0))
        from charge
    """).fetchone()


for case in fixture["cases"]:
    bookings=case.get("bookings",[1000,1000])
    rows=[("one",fixture["readings"][0],bookings[0]),
          ("one" if case["second"]=="same" else None,fixture["readings"][1],bookings[1])]
    observed,committed,unrealized=totals(rows)
    h=fixture["host"]
    used=h["totalMegabytes"]-h["availableMegabytes"]
    floor=1000
    unmanaged=used-observed
    budget=(h["totalMegabytes"]-floor-unmanaged)*8//10
    headroom=min(h["availableMegabytes"]-floor-unrealized,budget-committed)
    drain=min(h["availableMegabytes"]+observed-floor,budget)
    assert (unmanaged,headroom,drain,unrealized)==tuple(case[key] for key in ("unmanaged","headroom","drained","unrealized")),case
print(f"Independent SQLite ledger checked {len(fixture['cases'])} scoped cases")

record=json.loads((ticket/"🗑️generated/routes/capacity-paired-health.json").read_bytes())
grants=[row for row in record["grants"] if row["pid"]==85173]
assert len(grants)==2 and len({(row["bootAtMs"],row["startMs"]) for row in grants})==1
values=[row["observedMegabytes"] for row in grants]
print(f"Paired health witness same process: {values}; redundant resident observation {sum(values)-max(values)} MiB")
