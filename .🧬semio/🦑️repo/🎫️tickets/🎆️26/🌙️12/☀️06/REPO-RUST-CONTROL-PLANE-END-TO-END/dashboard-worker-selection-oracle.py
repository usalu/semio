"""🖱️ Derive the selected Fleet worker from explicit choices and visible ids using SQLite."""
from pathlib import Path
import json
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🔬️unit/📊️fleet/worker-selection.json")
data = json.loads(fixture.read_text())
query = """
WITH RECURSIVE events(at, event) AS (
  SELECT key + 1, value FROM json_each(?1)
), state(step, origins, term, worker) AS (
  SELECT 0, json_extract(?2, '$.origins'), '', json_extract(?2, '$.selected')
  UNION ALL
  SELECT at, COALESCE(json_extract(event, '$.origins'), origins),
    COALESCE(json_extract(event, '$.filter'), term),
    CASE
      WHEN json_extract(event, '$.click') IS NOT NULL THEN json_extract(event, '$.click')
      WHEN json_extract(event, '$.down') IS NOT NULL THEN json_extract(event, '$.down')
      WHEN json_type(event, '$.filter') IS NOT NULL AND instr(worker, json_extract(event, '$.filter')) > 0
        AND worker IN (SELECT value FROM json_each(COALESCE(json_extract(event, '$.origins'), origins))) THEN worker
      WHEN json_type(event, '$.filter') IS NOT NULL THEN (
        SELECT value FROM json_each(COALESCE(json_extract(event, '$.origins'), origins))
        WHERE instr(value, json_extract(event, '$.filter')) > 0 ORDER BY key LIMIT 1
      )
      ELSE worker
    END
  FROM state JOIN events ON step + 1 = at
)
SELECT CASE WHEN worker IN (SELECT value FROM json_each(origins)) AND instr(worker, term) > 0 THEN worker END
FROM state WHERE step > 0 ORDER BY step
"""
with sqlite3.connect(":memory:") as db:
    for case in data["cases"]:
        observed = [result[0] for result in db.execute(query, (json.dumps(case["steps"]), json.dumps(data["initial"])))]
        assert observed == [step["expected"] for step in case["steps"]], (case["name"], observed)
        print(case["name"], observed)
