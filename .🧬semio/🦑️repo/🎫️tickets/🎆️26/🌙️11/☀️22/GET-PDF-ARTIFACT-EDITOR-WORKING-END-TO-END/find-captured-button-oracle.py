import json
import sqlite3
import sys

db = sqlite3.connect(":memory:")
with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
for vector in cases:
    (actual,) = db.execute("""
        SELECT CASE WHEN json_extract(:entry, '$.editing') = 1
              AND json_type(:entry, '$.payload') = 'object'
              AND json_type(:entry, '$.render') = 'object'
              AND json_type(:entry, '$.admitted') = 'object'
              AND json_extract(:entry, '$.render.instance') = json_extract(:entry, '$.admitted.instance')
              AND json_extract(:entry, '$.render.document') = json_extract(:entry, '$.admitted.document')
              AND json_extract(:entry, '$.render.revision') = json_extract(:entry, '$.admitted.revision')
            THEN json_extract(:entry, '$.payload') END
    """, {"entry": json.dumps(vector, ensure_ascii=False)}).fetchone()
    assert (json.loads(actual) if actual else None) == vector["expected"], vector["title"]
print(f"{len(cases)} captured Find vectors passed in SQLite {sqlite3.sqlite_version}.")
