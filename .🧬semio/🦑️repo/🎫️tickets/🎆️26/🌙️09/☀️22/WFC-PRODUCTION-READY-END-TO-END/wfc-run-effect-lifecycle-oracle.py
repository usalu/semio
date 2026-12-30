import json
import sqlite3
from pathlib import Path

cases = json.loads((Path(__file__).parent / "wfc-run-effect-lifecycle-cases.json").read_text())
for case in cases:
    db = sqlite3.connect(":memory:")
    db.executescript("""
      CREATE TABLE run (identity TEXT PRIMARY KEY, state TEXT NOT NULL);
      CREATE TABLE active (identity TEXT NOT NULL);
      CREATE TABLE queue (ticket TEXT PRIMARY KEY, owner TEXT NOT NULL, identity TEXT, consumed INTEGER DEFAULT 0);
    """)
    accepted = []
    for event in case["events"]:
        kind = event["kind"]
        if kind == "start":
            identity = json.dumps(event["identity"], sort_keys=True)
            db.execute("UPDATE run SET state='superseded' WHERE state IN ('active','complete','retired')")
            db.execute("DELETE FROM active")
            db.execute("INSERT INTO run VALUES (?, 'active')", (identity,))
            db.execute("INSERT INTO active VALUES (?)", (identity,))
        elif kind == "queue":
            owner = event["owner"]
            identity = db.execute("SELECT identity FROM active").fetchone()[0] if owner == "run" else None
            db.execute("INSERT INTO queue(ticket,owner,identity) VALUES (?,?,?)", (event["ticket"],owner,identity))
        elif kind in ("complete", "cancel", "retire"):
            state = {"complete":"complete", "cancel":"cancelled", "retire":"retired"}[kind]
            if kind == "retire":
                db.execute("UPDATE run SET state=? WHERE identity=(SELECT identity FROM active) AND state='complete'", (state,))
            else:
                db.execute("UPDATE run SET state=? WHERE identity=(SELECT identity FROM active)", (state,))
        elif kind == "deliver":
            row = db.execute("SELECT q.owner,q.consumed,r.state FROM queue q LEFT JOIN run r ON r.identity=q.identity WHERE q.ticket=?", (event["ticket"],)).fetchone()
            if row and row[1] == 0 and (row[0] != "run" or row[2] in ("active","complete","retired")):
                accepted.append(event["ticket"])
                db.execute("UPDATE queue SET consumed=1 WHERE ticket=?", (event["ticket"],))
    assert accepted == case["accepted"], (case["id"], accepted)
    db.close()
print(f"SQLite event oracle: {len(cases)} proposed lifecycle cases pass")
