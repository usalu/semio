"""🧪 Validate neutral Check In grouping fixtures against SQLite."""
import json,sqlite3
from pathlib import Path
here=Path(__file__).resolve().parent
rows=json.loads((here/"cad-checkin-flat-vectors.json").read_text())
with sqlite3.connect(":memory:") as db:
 for row in rows:
  count,flat=db.execute("select count(*), coalesce(json_group_array(value), json_array()) from (select v.value as value from json_each(?) as g, json_each(g.value) as v order by cast(g.key as integer), cast(v.key as integer))",(json.dumps(row["groups"]),)).fetchone()
  oracle=None if row["cancelAfter"] is not None and row["cancelAfter"]<=count else [count]+json.loads(flat)
  assert oracle==row["wire"],row["id"]
print(f"{len(rows)} fixture vectors matched SQLite")
