import json, sqlite3
from pathlib import Path
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🧫️fixtures/interaction-scopes.json")
rows=json.loads(p.read_text())
db=sqlite3.connect(":memory:")
query="""SELECT CASE WHEN ? NOT IN ('select','clear','select-all') THEN 'none' WHEN EXISTS(SELECT 1 FROM json_each(?) WHERE value='worksheets') THEN CASE WHEN EXISTS(SELECT 1 FROM json_each(?) WHERE value<>'worksheets') THEN 'full' ELSE 'sheets' END WHEN EXISTS(SELECT 1 FROM json_each(?) WHERE value='cells') THEN 'engagements' ELSE 'none' END"""
for row in rows:
 d=json.dumps(row['domains']); assert db.execute(query,(row['verb'],d,d,d)).fetchone()[0]==row['scope'],row
print(f"{len(rows)} interaction cases agree with SQLite JSON1")
