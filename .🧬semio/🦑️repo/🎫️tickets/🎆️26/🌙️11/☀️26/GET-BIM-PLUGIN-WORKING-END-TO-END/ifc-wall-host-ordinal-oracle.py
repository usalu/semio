import json
import sqlite3
from pathlib import Path


def scan(ids, host):
    """🔎 Mirror the single-byte transition of the staged wall-host lookup."""
    ids = [row.encode("utf-8") for row in ids]
    key = host.encode("utf-8")
    lower, upper, at = 0, len(ids), 0
    while lower < upper:
        middle = lower + (upper - lower) // 2
        candidate = ids[middle]
        a = candidate[at] if at < len(candidate) else -1
        b = key[at] if at < len(key) else -1
        if a < b:
            lower, at = middle + 1, 0
        elif a > b:
            upper, at = middle, 0
        elif a >= 0:
            at += 1
        else:
            return middle
    return None


fixture = json.loads(Path(__file__).with_name("ifc-wall-host-ordinal.vectors.json").read_text(encoding="utf-8"))
assert fixture["version"] == 1
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE wall (id TEXT COLLATE BINARY PRIMARY KEY)")
    for case in fixture["cases"]:
        ids, key, expected = case["ids"], case["key"], case["ordinal"]
        db.execute("DELETE FROM wall")
        db.executemany("INSERT INTO wall VALUES (?)", ((row,) for row in reversed(ids)))
        order = [row[0] for row in db.execute("SELECT id FROM wall ORDER BY CAST(id AS BLOB)")]
        assert order == ids, case
        (ordinal,) = db.execute(
            "SELECT CASE WHEN EXISTS (SELECT 1 FROM wall WHERE id = ?) THEN (SELECT COUNT(*) FROM wall WHERE CAST(id AS BLOB) < CAST(? AS BLOB)) END",
            (key, key),
        ).fetchone()
        assert scan(ids, key) == ordinal == expected, case
print(f"{len(fixture['cases'])} IFC host ordinal cases agree with SQLite")
