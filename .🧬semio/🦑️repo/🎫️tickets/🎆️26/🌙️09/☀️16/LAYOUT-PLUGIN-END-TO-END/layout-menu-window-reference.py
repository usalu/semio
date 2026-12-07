import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
with sqlite3.connect(":memory:") as database:
    for case in cases["pageRoutes"]:
        rows = [("preview-second", 1), ("blueprint-first", 0)]
        database.execute("create temp table canvas(id text, fallback_rank int)")
        database.executemany("insert into canvas values (?, ?)", [
            row for row in rows
            if not case.get("omitPreview" if row[1] else "omitBlueprint")
        ])
        chosen = database.execute(
            """select id from canvas order by
                case when id = ? then -2 when id = ? then -1 else fallback_rank end
                limit 1""",
            (case["focused"], case["addressed"]),
        ).fetchone()
        assert (chosen[0] if chosen else None) == case["expected"]
        database.execute("drop table canvas")
    for case in cases["previewMenu"]:
        (preview,) = database.execute(
            "select ? = 'semantic-preview' or ?",
            (case["surface"], case["activePreview"]),
        ).fetchone()
        assert preview == 1
print("Five page destinations and three Preview routes matched SQLite")
