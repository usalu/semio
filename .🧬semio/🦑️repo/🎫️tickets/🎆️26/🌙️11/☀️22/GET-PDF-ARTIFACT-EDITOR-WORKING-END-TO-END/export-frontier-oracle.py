"""🧭 Independently evaluate time-driven export frontier vectors with SQLite."""
import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("export-frontier-vectors.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE state (generation INTEGER, started INTEGER, moved INTEGER, preparation INTEGER, bytes INTEGER, terminal INTEGER)")
for case in fixture["cases"]:
    db.execute("DELETE FROM state")
    db.execute("INSERT INTO state VALUES (7, 0, 0, 0, 0, 0)")
    results = []
    for index, event in enumerate(case["events"]):
        generation, started, moved, prep, size, terminal = db.execute("SELECT * FROM state").fetchone()
        now = event["at"]
        if terminal:
            result = "terminal"
        elif now - started >= fixture["deadlineMs"]:
            result = "deadline"
            db.execute("UPDATE state SET terminal=1")
        elif event["generation"] != generation:
            result = "wrong-owner"
        elif event["prepare"] < prep or event["bytes"] < size:
            result = "regression"
        elif event.get("cancel", False):
            result = "cancelled"
            db.execute("UPDATE state SET terminal=1")
        else:
            advanced = index == 0 or event["prepare"] > prep or event["bytes"] > size
            if advanced:
                db.execute("UPDATE state SET moved=?, preparation=?, bytes=?", (now, event["prepare"], event["bytes"]))
                moved = now
            result = ("progress" if advanced else "duplicate") + (":burst" if now - moved < fixture["burstMs"] else ":backoff")
        results.append(result)
    if results != case["expected"]:
        raise AssertionError(f"{case['id']}: {results!r} != {case['expected']!r}")
    print(f"{case['id']}: ok")
