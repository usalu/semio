"""🔎️ SQLite transaction oracle for the proposed replacement policy; no production API is exercised."""
import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("replacement-selection-transaction.json").read_text())
for case in fixture["cases"]:
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE doc(id TEXT NOT NULL); CREATE TABLE selected(domain TEXT NOT NULL,id TEXT NOT NULL, PRIMARY KEY(domain,id));")
    db.execute("INSERT INTO doc VALUES (?)", (fixture["old"]["document"],))
    for domain in ("strokes", "points", "other"):
        db.executemany("INSERT INTO selected VALUES (?,?)", ((domain, item) for item in fixture["old"][domain]))
    db.commit()
    db.execute("BEGIN")
    db.execute("UPDATE doc SET id = ?", (case["newDocument"],))
    if case["outcome"] != "ordinary":
        db.execute("DELETE FROM selected WHERE domain IN ('strokes','points')")
    if case["outcome"] in ("commit", "ordinary"):
        db.commit()
    else:
        db.rollback()
    actual = {"document": db.execute("SELECT id FROM doc").fetchone()[0]}
    for domain in ("strokes", "points", "other"):
        actual[domain] = [row[0] for row in db.execute("SELECT id FROM selected WHERE domain = ? ORDER BY id", (domain,))]
    assert actual == case["expected"], case["id"]
    print(case["id"], "ok")
    db.close()
