import json
import sqlite3
import sys

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
db = sqlite3.connect(":memory:")
for case in cases:
    (result,) = db.execute("""
        WITH coordinates AS (
            SELECT max(:px, :hx) - :px AS l, max(:py, :hy) - :py AS t,
                   min(:px + :pw, :hx + :hw) - :px AS r,
                   min(:py + :ph, :hy + :hh) - :py AS b
        )
        SELECT CASE WHEN r > l AND b > t THEN json_array(l, t, r, b) END FROM coordinates
    """, dict(zip(("px", "py", "pw", "ph", "hx", "hy", "hw", "hh"), case["page"] + case["hit"]))).fetchone()
    assert (json.loads(result) if result is not None else None) == case["expected"], case["name"]
print(f"{len(cases)} Find framing vectors passed in SQLite {sqlite3.sqlite_version}.")
