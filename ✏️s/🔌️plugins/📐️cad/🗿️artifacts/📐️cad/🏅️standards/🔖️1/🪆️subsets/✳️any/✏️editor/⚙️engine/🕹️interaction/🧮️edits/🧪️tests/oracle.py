"""📐️ SQLite independently chooses the shortest per-object outline depth and verifies segment endpoints."""
from json import loads
from math import dist
from pathlib import Path
from sqlite3 import connect

fixture = loads(Path(__file__).with_name("segments.json").read_text(encoding="utf-8"))
with connect(":memory:") as db:
    db.execute("CREATE TABLE segments (object INTEGER, ordinal INTEGER, x INTEGER, y INTEGER)")
    for case in fixture["cases"]:
        db.execute("DELETE FROM segments")
        db.executemany(
            "INSERT INTO segments VALUES (?, ?, ?, ?)",
            ((obj, index, index, obj * 10) for obj, available in enumerate(case["available"]) for index in range(available)),
        )
        chosen = db.execute(
            """
            SELECT object, x, y, x + 1, y
            FROM (SELECT * FROM segments ORDER BY ordinal, object LIMIT ?)
            ORDER BY object, ordinal
            """,
            (case["limit"],),
        ).fetchall()
        expected = [(obj, i, obj * 10, i + 1, obj * 10) for obj, visible in enumerate(case["visible"]) for i in range(visible)]
        assert chosen == expected, case["name"]
        assert sum(dist((x, y), (ex, ey)) for _, x, y, ex, ey in chosen) == len(chosen)
print(f"{len(fixture['cases'])} SQLite outline cases")
