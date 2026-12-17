"""🧮 Check prepared session closure vectors with SQLite."""
from pathlib import Path
import json,sqlite3
v=json.loads(Path(__file__).with_name("qualified-session-closure-fixture.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table edge(parent text,child text)")
    db.executemany("insert into edge values (?,?)",v["edges"])
    for case in v["cases"]:
        names=case["ids"]
        missing=db.execute("select count(*) from edge where parent in (select value from json_each(?)) and child not in (select value from json_each(?))",(json.dumps(names),json.dumps(names))).fetchone()[0]
        assert ("space" in names and all(x in v["nodes"] for x in names) and missing==0)==case["accepted"]
print("SQLite prepared session closure vectors passed")
