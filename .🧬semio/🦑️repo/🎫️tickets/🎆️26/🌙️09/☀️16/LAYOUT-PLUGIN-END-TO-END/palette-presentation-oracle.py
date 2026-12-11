import json
import sqlite3
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔎️ShellSearch/🧪️tests/🧫️fixtures/🖼️presentation.json"
database = sqlite3.connect(":memory:")
rows = database.execute("""
with recursive steps as (
    select cast(key as integer) as n, value from json_each(?)
), trace(n, state) as (
    select -1, 'idle'
    union all
    select steps.n, case
        when json_extract(steps.value, '$.op') = 'admit' then 'awaiting'
        when json_extract(steps.value, '$.op') = 'seal'
          and json_extract(steps.value, '$.closed')
          and (trace.state = 'awaiting' or trace.state like 'candidate:%')
          then 'candidate:' || json_extract(steps.value, '$.id')
        when json_extract(steps.value, '$.op') = 'ack'
          and trace.state = 'candidate:' || json_extract(steps.value, '$.id') then 'idle'
        else trace.state end
    from trace join steps on steps.n = trace.n + 1
)
select steps.n, trace.state, json_extract(steps.value, '$.expected')
from trace join steps on steps.n = trace.n order by steps.n
""", (fixture.read_text(encoding="utf-8"),)).fetchall()
assert len(rows) == len(json.loads(fixture.read_text(encoding="utf-8")))
assert all(actual == expected for _, actual, expected in rows), rows
print(f"{len(rows)} presentation transitions pass")
