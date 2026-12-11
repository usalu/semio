import json
import sqlite3
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔎️ShellSearch/🧪️tests/🧫️fixtures/🎹️palette-admission.json"
database = sqlite3.connect(":memory:")
rows = database.execute("""
select key,
       json_extract(value, '$.query') = case when json_extract(value, '$.valid') then '' else 'no matching command' end,
       json_extract(value, '$.selected') = case when json_extract(value, '$.valid') then 0 else 99 end,
       json_extract(value, '$.open') = not json_extract(value, '$.valid'),
       json_extract(value, '$.focused') = not json_extract(value, '$.valid'),
       json_extract(value, '$.error') = (json_extract(value, '$.valid') and json_extract(value, '$.dispatchRefused'))
from json_each(?) order by key
""", (fixture.read_text(encoding="utf-8"),)).fetchall()
assert {row[0] for row in rows} == {"accepted", "refused", "invalid"}
assert all(all(row[1:]) for row in rows), rows
print(json.dumps({row[0]: "pass" for row in rows}, sort_keys=True))
