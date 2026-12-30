import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
db = sqlite3.connect(":memory:")
for case in cases:
    (actual,) = db.execute("""
        SELECT CASE WHEN json_type(:value) = 'array'
           AND NOT EXISTS (SELECT 1 FROM json_each(:value)
             WHERE type <> 'text' OR value = '' OR instr(value, char(10)) OR instr(value, char(13)))
        THEN coalesce((SELECT group_concat(value, char(10))
             FROM (SELECT value FROM json_each(:value) ORDER BY key)), '') END
    """, {"value": json.dumps(case["layers"], ensure_ascii=False)}).fetchone()
    assert actual == case["expected"], case["name"]
assert len(cases[0]["expected"].encode()) > 512
print(f"{len(cases)} layer argument vectors passed in SQLite {sqlite3.sqlite_version}.")
