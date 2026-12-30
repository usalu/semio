"""🧾️ Decide exact Pages browser report admission with an independent SQL join."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("reconcile-pages-acceptance-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.executescript("""
        CREATE TABLE planned (ordinal INTEGER, name TEXT);
        CREATE TABLE results (ordinal INTEGER, name TEXT, exit_code INTEGER, digest TEXT);
        CREATE TABLE received (ordinal INTEGER, name TEXT, ok INTEGER, digest TEXT);
    """)
    for case in cases:
        db.executescript("DELETE FROM planned; DELETE FROM results; DELETE FROM received;")
        db.executemany("INSERT INTO planned VALUES (?, ?)", enumerate(case["jobs"]))
        witness = case.get("evidence")
        if not case.get("missing"):
            db.executemany("INSERT INTO results VALUES (?, ?, ?, ?)", [
                (i, name, status, None if witness == "unbound" else "actual")
                for i, (name, status) in enumerate(case["reported"])
            ])
        db.executemany("INSERT INTO received VALUES (?, ?, ?, ?)", [
            (i, "different" if witness == "wrong-job" else name, witness != "failed", "after" if witness == "changed" else "actual")
            for i, name in enumerate(case["jobs"])
        ])
        success = db.execute("""
            SELECT ? = 'exact' AND ? = 'exact' AND NOT ? AND
                (SELECT count(*) FROM results) = (SELECT count(*) FROM planned) AND
                NOT EXISTS (
                    SELECT 1 FROM planned p WHERE NOT EXISTS (
                        SELECT 1 FROM results r JOIN received e USING (ordinal, name, digest)
                        WHERE p.ordinal = r.ordinal AND p.name = r.name AND r.exit_code = 0 AND e.ok
                    )
                )
        """, (case.get("site", "exact"), case.get("identity", "exact"), case.get("interrupted", False))).fetchone()[0]
        assert bool(success) == case["pass"], case["name"]
print(f"{len(cases)} independent SQLite report reconciliation controls passed")
