"""🧮 Check fleet observations against SQLite aggregates and the published JSON contracts."""
import json
import sqlite3
from pathlib import Path
import jsonschema

root = Path(__file__).parent
db = sqlite3.connect(":memory:")
load = lambda file: json.loads((root / file).read_text(encoding="utf-8"))
db.execute("create table votes(observer, age, allowed, incident)")
for case in load("🔣️.json"):
    db.execute("delete from votes")
    db.executemany("insert into votes values(?,?,?,?)", [
        (i, case.get("age", 0) if i == 1 else 0, not (i == 2 and case.get("veto")), int(bool(i == 1 and case.get("mismatch"))))
        for i in range(case["votes"])
    ])
    decision, = db.execute("""select count(distinct observer) >= 2 and min(allowed) and max(incident)=0
        from votes where age between 0 and 45000""").fetchone()
    assert bool(decision) == case["want"], case
for case in load("📋️.json"):
    status, = db.execute("""select case when ? is null then 'unavailable'
        when ? between 0 and 45000 then 'online' else 'stale' end""", (case["watts"], case["age"])).fetchone()
    assert status == case["expected"], case
for name in ["inventory", "authority"]:
    jsonschema.Draft202012Validator.check_schema(load("../🧬️" + name + ".json"))
