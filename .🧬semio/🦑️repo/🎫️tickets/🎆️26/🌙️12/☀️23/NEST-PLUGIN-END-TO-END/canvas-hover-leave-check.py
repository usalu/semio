from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("canvas-hover-leave.json").read_text())
db = sqlite3.connect(":memory:")
for case in cases:
    db.execute("DROP TABLE IF EXISTS state")
    db.execute("CREATE TABLE state (hover TEXT, cursor INTEGER, held INTEGER, peer TEXT)")
    db.execute("INSERT INTO state VALUES (?, ?, ?, ?)", ("", 0, 0, ""))
    for event in case["events"]:
        if event.startswith("hover:"):
            db.execute("UPDATE state SET hover=?, cursor=1", (event[6:],))
        elif event.startswith("peer:"):
            db.execute("UPDATE state SET peer=?", (event[5:],))
        elif event == "press":
            db.execute("UPDATE state SET held=1")
        elif event == "leave":
            db.execute("UPDATE state SET hover=CASE WHEN held=0 THEN ? ELSE hover END, cursor=CASE WHEN held=0 THEN 0 ELSE cursor END", ("",))
        else:
            raise AssertionError(event)
    hover, cursor, held, peer = db.execute("SELECT hover,cursor,held,peer FROM state").fetchone()
    assert (hover, bool(cursor), peer) == (case["expected"], case["cursor"], case.get("peer", "")), case["name"]
print(f"SQLite model passed {len(cases)} hover-leave cases")
