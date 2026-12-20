"""📬️ Verify shared Fleet audiences from the neutral delivery fixture with SQLite."""

import json
import sqlite3
from pathlib import Path


FIXTURE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🌀️control-plane/📬️delivery.json")
QUERY = """
WITH shipment AS (SELECT json(?) AS body),
eligible AS (
  SELECT json_extract(watch.value, '$.id') AS id,
         json_extract(body, '$.requester') AS publication
  FROM shipment, json_each(body, '$.watches') AS watch
  WHERE json_extract(watch.value, '$.source') = json_extract(body, '$.source')
    AND json_extract(watch.value, '$.request.range') = json_extract(body, '$.request.range')
    AND json_extract(watch.value, '$.request.columns') = json_extract(body, '$.request.columns')
    AND json_extract(watch.value, '$.request.origin') IS json_extract(body, '$.request.origin')
    AND (json_extract(watch.value, '$.due')
         OR json_extract(watch.value, '$.id') = json_extract(body, '$.requester'))
)
SELECT json_group_array(id), count(*), count(DISTINCT publication)
FROM (SELECT * FROM eligible ORDER BY id)
"""

if __name__ == "__main__":
    sharing = json.loads(FIXTURE.read_text(encoding="utf-8"))["fleet"]["sharing"]
    with sqlite3.connect(":memory:") as database:
        ids, controls, frames = database.execute(QUERY, (json.dumps(sharing),)).fetchone()
    assert json.loads(ids) == sharing["receives"], ids
    assert controls > frames == 1, (controls, frames)
    print(f"SQLite verified {controls} control deliveries share {frames} publication")
