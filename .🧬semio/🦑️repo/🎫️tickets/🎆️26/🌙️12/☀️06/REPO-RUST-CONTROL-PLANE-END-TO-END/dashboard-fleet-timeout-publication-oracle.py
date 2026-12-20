"""⌛ Verify the Fleet timeout audience against its neutral watch fixture."""

import json
import sqlite3
from pathlib import Path


FIXTURE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🌀️control-plane/fleet-timeout-publication.json")
QUERY = """
WITH source(body) AS (VALUES (?)),
audience AS (
  SELECT json_extract(watch.value, '$.id') AS id,
         json_extract(watch.value, '$.due') AS due,
         json_extract(watch.value, '$.request.range') = json_extract(body, '$.request.range')
         AND json_extract(watch.value, '$.request.columns') = json_extract(body, '$.request.columns')
         AND json_extract(watch.value, '$.request.origin') IS json_extract(body, '$.request.origin') AS matches
  FROM source, json_each(body, '$.watches') AS watch
)
SELECT id, CASE WHEN due THEN CASE WHEN matches THEN 'saved_unavailable' ELSE 'unavailable' END END,
       due AND matches
FROM audience ORDER BY id
"""

if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as database:
        actual = database.execute(QUERY, (json.dumps(fixture),)).fetchall()
    expected = [(watch["id"], watch["store"], watch["shared"]) for watch in fixture["watches"]]
    assert actual == expected, actual
    print(f"SQLite verified {len(expected)} timeout watches, including {sum(row[2] for row in actual)} recipients of one scoped fallback")
