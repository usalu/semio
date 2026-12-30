"""🧮️ Compares the mounted roster to the authored Norm and stdio tags with SQLite."""

import json
import sqlite3
import sys
from pathlib import Path

root = Path(sys.argv[1])
hub = root / "🌎️hub"
compositions = hub / "🧩️compositions"
roster = hub / "🧪️tests" / "🔄️catalog-live" / "📋️index" / "🔣️.json"
owners = [
    owner
    for composition in ("📕️norm", "🗄️stdio")
    for owner in json.loads((compositions / composition / "🧩️composition" / "🔣️.json").read_text(encoding="utf-8"))["owners"]
]
query = """
WITH owners AS (
  SELECT value ->> '$.id' AS id, value -> '$.tags' AS tags FROM json_each(?)
), roster AS (
  SELECT root.key AS tag, member.value AS id
  FROM json_each(?) AS root, json_each(root.value) AS member
), authored AS (
  SELECT tag.value AS tag, owners.id
  FROM owners, json_each(owners.tags) AS tag
), missing AS (
  SELECT tag, id FROM authored
  EXCEPT SELECT tag, id FROM roster
), unexpected AS (
  SELECT roster.tag, roster.id FROM roster JOIN owners USING (id)
  EXCEPT SELECT tag, id FROM authored
)
SELECT 'missing', tag, id FROM missing
UNION ALL
SELECT 'unexpected', tag, id FROM unexpected
"""
with sqlite3.connect(":memory:") as database:
    differences = database.execute(query, (json.dumps(owners), roster.read_text(encoding="utf-8"))).fetchall()
assert not differences, differences
print(f"Mounted groups match the authored tags of {len(owners)} owners.")
