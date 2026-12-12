from pathlib import Path
import json, sqlite3

vectors = json.loads(Path(__file__).with_name("ifc-inference-retirement-vectors.json").read_text())
order = vectors["classes"]
assert vectors["version"] == 1 and len(order) == len(set(order))
for case in vectors["cases"]:
    db = sqlite3.connect(":memory:")
    db.execute("create table held (name text primary key, ordinal integer unique)")
    db.executemany("insert into held values (?, ?)", [(name, order.index(name)) for name in case["held"]])
    canceled = False
    for action in case["actions"]:
        if action == "cancel":
            assert not canceled
            canceled = True
            continue
        assert canceled
        kind, name = action.split(":", 1)
        row = db.execute("select name from held order by ordinal limit 1").fetchone()
        assert row == (name,) and kind in ("deny", "close"), case["name"]
        if kind == "close":
            db.execute("delete from held where name = ?", (name,))
    actual = [row[0] for row in db.execute("select name from held order by ordinal")]
    assert canceled and actual == case["remaining"], (case["name"], actual)
    db.close()
print(f"{len(vectors['cases'])} retirement ownership vectors passed SQLite oracle")
