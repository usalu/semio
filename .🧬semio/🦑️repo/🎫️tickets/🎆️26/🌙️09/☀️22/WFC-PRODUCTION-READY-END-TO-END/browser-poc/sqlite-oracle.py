import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("cases.json").read_text(encoding="utf-8"))["cases"]
db = sqlite3.connect(":memory:")
query = """
WITH RECURSIVE assignments(n, a) AS (
  SELECT 0, json_array()
  UNION ALL
  SELECT n + 1, json_insert(a, '$[#]', tile.key)
  FROM assignments, json_each(:tiles) tile
  WHERE n < :width * :height
)
SELECT a FROM assignments
WHERE n = :width * :height
  AND NOT EXISTS (
    SELECT 1 FROM json_each(:pins) pin
    WHERE json_extract(a, '$[' || pin.key || ']') != pin.value
  )
  AND NOT EXISTS (
    SELECT 1 FROM json_each(a) cell
    WHERE (cell.key % :width != :width - 1 AND
      json_extract(:tiles, '$[' || cell.value || '].edges[1]') !=
      json_extract(:tiles, '$[' || json_extract(a, '$[' || (cell.key + 1) || ']') || '].edges[3]'))
       OR (cell.key + :width < :width * :height AND
      json_extract(:tiles, '$[' || cell.value || '].edges[2]') !=
      json_extract(:tiles, '$[' || json_extract(a, '$[' || (cell.key + :width) || ']') || '].edges[0]'))
  )
ORDER BY a
"""
for case in cases:
    values = {"tiles": json.dumps(case["tiles"]), "pins": json.dumps(case["pins"]),
              "width": case["width"], "height": case["height"]}
    actual = sorted(json.loads(row[0]) for row in db.execute(query, values))
    assert actual == sorted(case["solutions"]), case["name"]
print("SQLite independently enumerated all neutral fixture solutions.")
