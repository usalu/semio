import json
import sqlite3
import sys
from pathlib import Path


cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["cases"]
db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE jobs (id TEXT PRIMARY KEY, instance INTEGER NOT NULL);
CREATE TABLE current (instance INTEGER PRIMARY KEY, job TEXT NOT NULL);
""")
for case in cases:
    db.execute("DELETE FROM jobs")
    db.execute("DELETE FROM current")
    for step in case["steps"]:
        instance, job = step["instance"], step["job"]
        if step["action"] == "bind":
            db.execute("INSERT INTO jobs VALUES (?, ?)", (job, instance))
            db.execute("INSERT INTO current VALUES (?, ?) ON CONFLICT(instance) DO UPDATE SET job = excluded.job", (instance, job))
        elif step["action"] == "complete":
            db.execute("DELETE FROM jobs WHERE id = ?", (job,))
            db.execute("DELETE FROM current WHERE job = ?", (job,))
        elif step["action"] == "close":
            db.execute("DELETE FROM jobs WHERE instance = ?", (instance,))
            db.execute("DELETE FROM current WHERE instance = ?", (instance,))
        else:
            raise SystemExit(f"Unknown action in {case['id']}: {step}")
        owned = [row[0] for row in db.execute("SELECT id FROM jobs ORDER BY id")]
        accepted = [row[0] for row in db.execute("SELECT job FROM current ORDER BY job")]
        if (owned, accepted) != (step["owned"], step["accepted"]):
            raise SystemExit(f"{case['id']} {step['action']}: owned={owned}, accepted={accepted}")
print(f"PASS {len(cases)} exact job render-ownership cases")
