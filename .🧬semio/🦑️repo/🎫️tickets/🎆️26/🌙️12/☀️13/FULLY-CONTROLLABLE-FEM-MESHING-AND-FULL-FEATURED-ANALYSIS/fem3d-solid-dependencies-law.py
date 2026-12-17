import json
import sqlite3
import sys
from pathlib import Path

fixture_path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name("fem3d-solid-dependencies.json")
fixture = json.loads(fixture_path.read_text(encoding="utf-8-sig"))
boundary = "edge" if "region" in fixture else "face"
db = sqlite3.connect(":memory:")
db.executescript("""
    PRAGMA foreign_keys = ON;
    CREATE TABLE solids (id TEXT PRIMARY KEY);
    CREATE TABLE load_cases (id TEXT PRIMARY KEY);
    CREATE TABLE face_supports (
        id TEXT PRIMARY KEY,
        solid TEXT NOT NULL REFERENCES solids(id) ON DELETE CASCADE,
        face INTEGER NOT NULL,
        fixed TEXT NOT NULL,
        stiffness REAL NOT NULL
    );
    CREATE TABLE face_loads (
        id TEXT PRIMARY KEY,
        solid TEXT NOT NULL REFERENCES solids(id) ON DELETE CASCADE,
        load_case TEXT NOT NULL REFERENCES load_cases(id),
        face INTEGER NOT NULL,
        fx REAL NOT NULL,
        fy REAL NOT NULL,
        fz REAL NOT NULL,
        fourth_component REAL
    );
    INSERT INTO solids VALUES ('authored'), ('unrelated');
""")
db.execute("INSERT INTO load_cases VALUES (?)", (fixture["caseId"],))
support = fixture["support"]
load = fixture["load"]
spring = support["springTx"] if boundary == "edge" else support["springTz"]
support_record = ("exact-support", "authored", support[boundary], support["fixed"], spring)
components = [load[key] for key in ("fx0", "fy0", "fx1", "fy1")] if boundary == "edge" else [load[key] for key in ("fx", "fy", "fz")] + [None]
load_record = ("exact-load", "authored", fixture["caseId"], load[boundary], *components)
db.execute("INSERT INTO face_supports VALUES (?, ?, ?, ?, ?)", support_record)
db.execute("INSERT INTO face_loads VALUES (?, ?, ?, ?, ?, ?, ?, ?)", load_record)
db.execute("INSERT INTO face_supports VALUES ('other-support', 'unrelated', 0, 'tz', 0)")
db.execute("INSERT INTO face_loads VALUES ('other-load', 'unrelated', ?, 1, 0, 0, 1, NULL)", (fixture["caseId"],))


def assert_removed():
    assert db.execute("SELECT id FROM solids").fetchall() == [("unrelated",)]
    assert db.execute("SELECT id FROM face_supports").fetchall() == [("other-support",)]
    assert db.execute("SELECT id FROM face_loads").fetchall() == [("other-load",)]
    assert db.execute("SELECT id FROM load_cases").fetchall() == [(fixture["caseId"],)]
    assert db.execute("PRAGMA foreign_key_check").fetchall() == []


db.execute("SAVEPOINT delete_solid")
db.execute("DELETE FROM solids WHERE id = 'authored'")
assert_removed()
db.execute("ROLLBACK TO delete_solid")
assert db.execute("SELECT * FROM face_supports WHERE id = 'exact-support'").fetchone() == support_record
assert db.execute("SELECT * FROM face_loads WHERE id = 'exact-load'").fetchone() == load_record
db.execute("DELETE FROM solids WHERE id = 'authored'")
assert_removed()
print(f"SQLite preserved exact {boundary} dependency identities and properties through Delete, Undo and Redo")
