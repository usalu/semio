from pathlib import Path
import json, sqlite3
p = Path("🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🎟️work/🧪️tests/🧫️fixtures/items.json")
v = json.loads(p.read_text())
db = sqlite3.connect(":memory:")
rows = db.execute("""select json_extract(value,'$.state'), json_extract(value,'$.expected'), case json_extract(value,'$.state') when 'terminal' then 0 when 'owner' then 1 when 'child' then case when json_extract(value,'$.child') is null then null else max(1,json_extract(value,'$.child')) end when 'recovery' then json_extract(value,'$.child') end from json_each(?,'$.vectors')""", (json.dumps(v),)).fetchall()
assert all(expected == actual for _, expected, actual in rows), rows
print("SQLite JSON1 frontier item vectors passed:", len(rows))
