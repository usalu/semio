from pathlib import Path
import json, sqlite3
p = next(Path("✏️s/🔌️plugins/🏛️architect").glob("**/✏️editor/🧵️validation-work/close-fixture.json"))
v = json.loads(p.read_text())
db = sqlite3.connect(":memory:")
rows = db.execute("""select json_extract(value,'$.result'), case when json_extract(value,'$.current_items') < json_extract(value,'$.quote_items') or json_extract(value,'$.fuel') < json_extract(value,'$.work') then 'blocked' else 'admit' end from json_each(?,'$.vectors')""", (json.dumps(v),)).fetchall()
assert all(expected == actual for expected, actual in rows), rows
print("SQLite JSON1 validation close gate vectors passed:", len(rows))
