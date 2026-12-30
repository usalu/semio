"""Independent SQLite reference for the release origin observation contract."""
import json
import sqlite3
from pathlib import Path

data = json.loads((Path(__file__).parent / "fixture.json").read_text())
assert data["version"] == 1
ids = set()
for case in data["cases"]:
    assert case["id"] not in ids
    ids.add(case["id"])
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE requests(seq INTEGER, path TEXT, method TEXT, status INTEGER, complete INTEGER); CREATE TABLE cores(path TEXT, role TEXT);")
    db.executemany("INSERT INTO requests VALUES (?, ?, ?, ?, ?)", ((r["seq"], r["path"], r["method"], r["status"], r["complete"]) for r in case["requests"]))
    db.executemany("INSERT INTO cores VALUES (?, ?)", ((p, role) for role, paths in case["corePaths"].items() for p in paths))
    unique = db.execute("SELECT count(*) = count(DISTINCT seq) FROM requests").fetchone()[0]
    before = db.execute("SELECT count(*) FROM requests JOIN cores USING(path) WHERE seq > ? AND seq <= ?", (case["start"], case["bootEnd"])).fetchone()[0]
    after = db.execute("SELECT count(*) FROM requests JOIN cores USING(path) WHERE role = 'binary' AND method = 'GET' AND status = 200 AND complete = 1 AND seq > ? AND seq <= ?", (case["bootEnd"], case["importEnd"])).fetchone()[0]
    assert (before == 0) == case["startupExpected"], case["id"]
    actual = bool(case["observer"] and unique and case["start"] < case["bootEnd"] < case["importEnd"] and before == 0 and after > 0)
    assert actual == case["expected"], case["id"]
    print(case["id"], "PASS")
