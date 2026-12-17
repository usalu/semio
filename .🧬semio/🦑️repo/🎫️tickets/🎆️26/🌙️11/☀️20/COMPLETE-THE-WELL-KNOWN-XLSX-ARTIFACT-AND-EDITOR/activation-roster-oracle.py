"""🧮 Check exact activation-roster vectors with SQLite."""
from pathlib import Path
import json,sqlite3
v=json.loads(Path(__file__).with_name("activation-roster-fixture.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table observed (id text primary key)")
    db.executemany("insert into observed values (?)",[(x,) for x in v["receipt"]])
    for case in v["cases"]:
        names=case["selected"]
        missing=db.execute("select count(*) from observed where id not in (select value from json_each(?))",(json.dumps(names),)).fetchone()[0]
        added=db.execute("select count(*) from json_each(?) where value not in (select id from observed)",(json.dumps(names),)).fetchone()[0]
        assert (missing==0 and added==0)==case["accepted"]
print("SQLite activation roster vectors passed")
