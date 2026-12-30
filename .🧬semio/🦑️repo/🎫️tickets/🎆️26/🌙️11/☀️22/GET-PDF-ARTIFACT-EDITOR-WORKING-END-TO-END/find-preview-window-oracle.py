import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    case = json.load(file)
db = sqlite3.connect(":memory:")
answer = db.execute("""
    SELECT json_extract(value, '$.id')
    FROM json_each(:objects)
    WHERE json_extract(value, '$.page') >= :first
      AND json_extract(value, '$.page') < :end
      AND json_extract(value, '$.hidden') = 0
      AND instr(json_extract(value, '$.text'), :query) > 0
    ORDER BY json_extract(value, '$.page'), key
""", {"objects": json.dumps(case["objects"]), "query": case["query"], "first": case["shown"][0], "end": case["shown"][1]}).fetchall()
assert [item[0] for item in answer] == case["expected"]
print(f"The {case['pages']}-page preview projection agrees with SQLite.")
