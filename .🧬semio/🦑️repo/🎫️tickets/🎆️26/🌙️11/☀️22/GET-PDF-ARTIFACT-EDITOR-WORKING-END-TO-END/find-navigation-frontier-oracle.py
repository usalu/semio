import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
db = sqlite3.connect(":memory:")
for case in cases:
    (used, selected) = db.execute("""
        WITH RECURSIVE moves AS (SELECT key, value FROM json_each(:moves)),
        walk(used, selected) AS (
          SELECT 0, :active
          UNION ALL
          SELECT used + 1,
            CASE WHEN :count = 0 THEN NULL
                 WHEN selected IS NULL THEN CASE WHEN value = 1 THEN 0 ELSE :count - 1 END
                 ELSE (selected + value + :count) % :count END
          FROM walk JOIN moves ON key = used
          WHERE :complete OR
            (value = 1 AND (selected IS NULL AND :count > 0 OR selected + 1 < :count)) OR
            (value = -1 AND selected > 0 AND selected < :count)
        )
        SELECT used, selected FROM walk ORDER BY used DESC LIMIT 1
    """, {**case, "moves": json.dumps(case["moves"])}).fetchone()
    assert (selected, case["moves"][used:]) == (case["expected"], case["pending"]), case["title"]
print(f"{len(cases)} queued Find navigation vectors passed in SQLite {sqlite3.sqlite_version}.")
