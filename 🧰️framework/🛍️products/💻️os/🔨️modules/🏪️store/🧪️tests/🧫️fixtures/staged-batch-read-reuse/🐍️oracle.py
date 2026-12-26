"""🧮️ Checks the staged batch vector with SQLite's lease table and atomic update."""
from pathlib import Path
import json
import sqlite3


fixture = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.executescript(
        "CREATE TABLE reads (slot INTEGER PRIMARY KEY, returned INTEGER NOT NULL);"
        "CREATE TABLE snapshot (n INTEGER NOT NULL);"
        "CREATE TABLE history (id INTEGER PRIMARY KEY);"
    )
    db.executemany("INSERT INTO reads VALUES (?, 1)", ((slot,) for slot in range(fixture["capacity"])))
    db.execute("INSERT INTO snapshot VALUES (?)", (fixture["initial"],))
    db.commit()
    before = db.execute("SELECT COUNT(*) FROM reads WHERE returned = 1").fetchone()[0]
    with db:
        db.execute("DELETE FROM reads WHERE returned = 1")
        for value in fixture["mutations"]:
            db.execute("INSERT INTO reads VALUES (0, 0)")
            db.execute("UPDATE snapshot SET n = ?", (value,))
            db.execute("DELETE FROM reads WHERE slot = 0")
        db.execute("INSERT INTO history DEFAULT VALUES")
    after, history, snapshot = db.execute(
        "SELECT (SELECT COUNT(*) FROM reads WHERE returned = 1), "
        "(SELECT COUNT(*) FROM history), (SELECT n FROM snapshot)"
    ).fetchone()
    observed = dict(returnedBefore=before, returnedAfter=after, historyEntries=history, snapshot=snapshot)
assert observed == fixture["expected"], observed
print(json.dumps(observed))
