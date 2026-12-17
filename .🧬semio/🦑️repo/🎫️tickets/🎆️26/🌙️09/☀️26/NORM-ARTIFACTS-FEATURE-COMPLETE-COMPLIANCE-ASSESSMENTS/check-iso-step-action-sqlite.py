"""🧪 Independently check selected STEP action wire cases with SQLite JSON."""
import json
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
FIXTURE = ROOT / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️ifc-geometry-route/🧪️tests/🔣️step-action.json"
rows = json.loads(FIXTURE.read_text())["cases"]
db = sqlite3.connect(":memory:")
db.execute("create table cases (body text not null)")
db.executemany("insert into cases values (?)", [(json.dumps(row, ensure_ascii=False),) for row in rows])
results = db.execute("""
select json_extract(body, '$.id'), json_extract(body, '$.valid'),
       json_type(body, '$.args') = 'object'
       and (select count(*) from json_each(body, '$.args')) = 1
       and json_type(body, '$.args.geometryId') = 'text'
       and length(json_extract(body, '$.args.geometryId')) between 1 and 256
from cases order by 1
""").fetchall()
assert len(results) == len(rows)
for name, expected, actual in results:
    assert bool(expected) == bool(actual), (name, expected, actual)
    print(name, bool(actual))
