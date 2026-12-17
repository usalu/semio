"""🖱️ Verify that a confirmation control at the first row is reachable in every viewport."""
from pathlib import Path
import json
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🔎️launcher/pointer-confirm.json")
vectors = json.loads(fixture.read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    result = db.execute("""
        WITH action(name, row) AS (VALUES ('confirm', 0)),
             visible AS (
                 SELECT json_extract(value, '$.locale') AS locale, json_extract(value, '$.page') AS page,
                        name, row
                   FROM json_each(?, '$.viewportCases'), action
                  WHERE row < json_extract(value, '$.page')
             )
        SELECT locale, page, json_extract(?, '$.command.id')
          FROM visible WHERE name = 'confirm' AND row = 0
    """, (json.dumps(vectors), json.dumps(vectors))).fetchall()
expected = [(case["locale"], case["page"], vectors["command"]["id"]) for case in vectors["viewportCases"]]
assert result == expected, (result, expected)
print(f"SQLite {sqlite3.sqlite_version}: {len(result)} expected command selections")
