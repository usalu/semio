import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as fixture:
    case = json.load(fixture)
with sqlite3.connect(":memory:") as database:
    retained = database.execute(
        """select entries.value
        from json_each(?) as entries
        where exists (select 1 from json_each(?) where value = entries.value)
        order by entries.key""",
        (json.dumps(case["selectedBefore"]), json.dumps(case["publishedFramesAfter"])),
    ).fetchall()
assert [value for (value,) in retained] == case["selectedAfter"]
print("Selection membership fixture passed with SQLite")
