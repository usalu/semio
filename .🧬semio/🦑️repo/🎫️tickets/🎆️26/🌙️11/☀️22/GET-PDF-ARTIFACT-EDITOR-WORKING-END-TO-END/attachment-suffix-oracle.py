import json
import pathlib
import sqlite3

source = pathlib.Path(__file__).with_name("attachment-suffix-vectors.json")
cases = json.loads(source.read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE names (id TEXT COLLATE BINARY PRIMARY KEY)")
    for case in cases:
        name = case["name"]
        names = case["ids"] + [f"{name} ({index})" for index in range(2, case.get("rangeUntil", 1) + 1)]
        db.execute("DELETE FROM names")
        db.executemany("INSERT OR IGNORE INTO names VALUES (?)", ((name,) for name in names))
        chosen = db.execute("""
            WITH RECURSIVE ordinal(n) AS (
                SELECT 1
                UNION ALL
                SELECT n + 1 FROM ordinal WHERE n <= (SELECT count(*) FROM names)
            ), candidates(n, id) AS (
                SELECT n, CASE WHEN n = 1 THEN :name ELSE printf('%s (%d)', :name, n) END FROM ordinal
            )
            SELECT id FROM candidates WHERE NOT EXISTS (SELECT 1 FROM names WHERE names.id = candidates.id)
            ORDER BY n LIMIT 1
        """, {"name": name}).fetchone()[0]
        assert chosen == case["expected"], (chosen, case["expected"])
        print(len(names), chosen)
