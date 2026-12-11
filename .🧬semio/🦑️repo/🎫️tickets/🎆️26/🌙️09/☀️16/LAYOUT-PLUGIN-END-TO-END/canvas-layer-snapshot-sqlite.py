import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)

with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE repaint (frame INTEGER PRIMARY KEY, source TEXT NOT NULL)")
    for case in cases:
        db.execute("DELETE FROM repaint")
        db.executemany("INSERT INTO repaint VALUES (?, ?)", enumerate(case["sources"]))
        rows = db.execute("""
            SELECT CASE WHEN json_type(source) = 'array' THEN source ELSE '[]' END
            FROM repaint ORDER BY frame
        """)
        records = [json.loads(row[0]) for row in rows]
        parses = db.execute("""
            SELECT count(*) FROM (
                SELECT source, lag(source) OVER (ORDER BY frame) AS previous FROM repaint
            ) WHERE previous IS NULL OR source <> previous
        """).fetchone()[0]
        assert records == case["records"]
        assert parses == case["parses"]
        print(case["name"], "parses", parses)
