from pathlib import Path
import json
import sqlite3

root = Path.cwd()
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🖱️input-contract/📷️lifetime.json"
database = sqlite3.connect(":memory:")
query = """
WITH RECURSIVE events AS (
  SELECT CAST(key AS INTEGER) AS ordinal, value AS step FROM json_each(?)
), state(ordinal, available, forgotten, pending, publications) AS (
  SELECT -1, 1, 0, NULL, json_array()
  UNION ALL
  SELECT events.ordinal,
    CASE step WHEN 'forget' THEN 0 WHEN 'seal' THEN 0
      WHEN 'unseal' THEN NOT forgotten ELSE available END,
    forgotten OR step = 'forget',
    CASE WHEN step = 'mount' AND available THEN 'tick'
      WHEN step = 'wheel' AND available THEN 'gesture'
      WHEN step IN ('seal', 'forget', 'advance') THEN NULL
      ELSE pending END,
    CASE WHEN step = 'advance' AND pending IS NOT NULL
      THEN json_insert(publications, '$[#]', pending) ELSE publications END
  FROM state JOIN events ON events.ordinal = state.ordinal + 1
)
SELECT publications FROM state ORDER BY ordinal DESC LIMIT 1
"""
for row in json.loads(fixture.read_text()):
    result = json.loads(database.execute(query, (json.dumps(row["steps"]),)).fetchone()[0])
    assert result == row["expected"], (row["name"], result)
    print(row["name"], result)
