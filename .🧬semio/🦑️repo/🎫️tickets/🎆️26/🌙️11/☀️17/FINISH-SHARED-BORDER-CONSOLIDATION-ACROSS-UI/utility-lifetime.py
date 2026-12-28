"""🧪 Independently rank mounted requests within each window lifetime using SQLite."""
import json
import sqlite3
from pathlib import Path

fixture = Path(__file__).resolve().parents[7] / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️requested-utility/lifetime.json"
trace = json.loads(fixture.read_text(encoding="utf-8"))
query = """
WITH events AS (
    SELECT key AS position, value ->> 0 AS state, value ->> 1 AS revision, value ->> 2 AS utility
    FROM json_each(?1, '$.events')
), lifetimes AS (
    SELECT *, sum(state = 'retired') OVER (ORDER BY position) AS lifetime FROM events
), ranked AS (
    SELECT *, max(revision) OVER (PARTITION BY lifetime ORDER BY position ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS previous
    FROM lifetimes WHERE state = 'mounted'
)
SELECT nullif(utility, '') FROM ranked
WHERE revision > previous AND (utility = '' OR utility IN (
    SELECT value FROM json_each(?1, '$.offered')
    INTERSECT SELECT value FROM json_each(?1, '$.registered')
)) ORDER BY position
"""
with sqlite3.connect(":memory:") as database:
    choices = [row[0] for row in database.execute(query, (json.dumps(trace),))]
assert choices == trace["writes"], choices
print(choices)

effects = json.loads((Path(__file__).resolve().parents[7] / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧰️utility-assignment/🧪️tests/🧫️fixtures/effect-owners.json").read_text(encoding="utf-8"))
ownership = """
SELECT CASE WHEN owned AND tool IN (SELECT value FROM json_each(?1,'$.tools')) THEN tool END,
       CASE WHEN owned AND utility IN (SELECT offered.value FROM json_each(?1,'$.windows') AS pane, json_each(pane.value) AS offered WHERE pane.key = window_id) THEN utility END
FROM (
  SELECT json_array(value ->> 0, value ->> 1, value ->> 2) = json_extract(?1,'$.program') AS owned,
         value ->> 3 AS tool, value ->> 4 AS window_id, value ->> 5 AS utility
  FROM json_each(?1,'$.cases') ORDER BY key
)
"""
with sqlite3.connect(":memory:") as database:
    assignments = database.execute(ownership, (json.dumps(effects),)).fetchall()
assert assignments == [tuple(row[-2:]) for row in effects["cases"]], assignments
print(assignments)
