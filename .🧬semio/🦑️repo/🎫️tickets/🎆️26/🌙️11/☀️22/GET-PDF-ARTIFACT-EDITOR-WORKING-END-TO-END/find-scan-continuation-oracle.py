import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
db = sqlite3.connect(":memory:")
for case in cases:
    reply = db.execute("""
        WITH custody AS (
          SELECT coalesce(:active = :incoming AND :source = 'same', 0) AS execute
        )
        SELECT :scanned + CASE WHEN execute THEN 32 ELSE 0 END,
          CASE WHEN NOT execute THEN :active
               WHEN :complete THEN NULL
               ELSE substr(:active, 1, instr(:active, ':'))
                    || (CAST(substr(:active, instr(:active, ':') + 1) AS integer) + 1) END
        FROM custody
    """, case).fetchone()
    assert reply == (case["expectedScanned"], case["expectedActive"]), case["title"]
print(f"{len(cases)} continuation custody vectors passed in SQLite {sqlite3.sqlite_version}.")
