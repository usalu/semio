import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
db = sqlite3.connect(":memory:")
for case in cases:
    per_page, per_slice = db.execute("""
        WITH budgets AS (
            SELECT coalesce(sum(value) OVER (ORDER BY key ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING), 0) first,
                   sum(value) OVER (ORDER BY key) last
            FROM json_each(:slices)
        ), fonts AS (
            SELECT pages.key AS page, font.value AS name
            FROM json_each(:pages) pages, json_each(pages.value) font
        )
        SELECT (SELECT count(*) FROM (SELECT DISTINCT page, name FROM fonts)),
               (SELECT count(*) FROM (SELECT DISTINCT first, name FROM fonts, budgets WHERE page >= first AND page < last))
    """, {"pages": json.dumps(case["pages"]), "slices": json.dumps(case["slices"])}).fetchone()
    assert (per_page, per_slice) == (case["perPage"], case["perSlice"]), case["name"]
print(f"{len(cases)} search font slice vectors passed in SQLite {sqlite3.sqlite_version}.")
