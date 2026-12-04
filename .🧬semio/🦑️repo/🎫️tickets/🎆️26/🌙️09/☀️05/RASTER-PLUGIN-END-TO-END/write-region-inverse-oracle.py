from contextlib import closing
from pathlib import Path
import json
import sqlite3
import sys

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
with closing(sqlite3.connect(":memory:")) as db:
    db.executescript("""
        PRAGMA foreign_keys = ON;
        CREATE TABLE asset (key TEXT PRIMARY KEY, pixels BLOB NOT NULL);
        CREATE TABLE canvas (
            target TEXT PRIMARY KEY,
            blank BLOB NOT NULL,
            image TEXT REFERENCES asset(key)
        );
    """)
    for case in fixture["cases"]:
        target = case["target"]
        blank = bytes(case["blank"]) * 4
        samples = bytes(case["samples"])
        with db:
            db.execute("INSERT INTO canvas VALUES (?, ?, NULL)", (target, blank))
            base = db.execute("SELECT * FROM canvas WHERE target = ?", (target,)).fetchone()
            db.execute("""
                INSERT INTO asset
                SELECT 'written', CAST(? || substr(blank, 5) AS BLOB)
                FROM canvas WHERE target = ?
            """, (samples, target))
            db.execute("UPDATE canvas SET image = 'written' WHERE target = ?", (target,))
            assert db.execute("SELECT pixels FROM asset").fetchone() == (samples + blank[4:],)
            detached = db.execute("""
                UPDATE canvas SET image = NULL WHERE target = ?
                RETURNING CASE target WHEN 'mask' THEN 'change-layer-mask' ELSE 'change-layer-pixels' END
            """, (target,)).fetchone()[0]
            removed = db.execute("DELETE FROM asset WHERE key = 'written' RETURNING 'remove-layer-asset'").fetchone()[0]
            expected = "change-layer-mask" if target == "mask" else "change-layer-pixels"
            assert (detached, removed) == (expected, "remove-layer-asset")
            assert db.execute("SELECT * FROM canvas WHERE target = ?", (target,)).fetchone() == base
            assert db.execute("SELECT count(*) FROM asset").fetchone() == (0,)
            print(target, detached, removed)
