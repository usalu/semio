from pathlib import Path
import json, sqlite3

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️bitmap-fill-publication/🔣️.json"
cases = json.loads(fixture.read_text())["cases"]
db = sqlite3.connect(":memory:")
db.execute("create table cases(id text, admitted integer, cancelled integer, contradiction integer, publish integer, pin integer)")
db.executemany("insert into cases values(:id,:admitted,:cancelled,:contradiction,:publishPreview,:pinAllowed)", cases)
rows = db.execute("select id from cases where publish != (admitted and not cancelled) or pin != (admitted and not cancelled and not contradiction)").fetchall()
assert not rows, rows
print(f"SQLite independently agrees with {len(cases)} publication and pin scenarios")
