"""🧮️ Verifies optional directed rule edits with SQLite JSON1 and COALESCE."""
import json
from pathlib import Path
import sqlite3
import sys

fixture = json.loads(Path(sys.argv[1]).read_text())
query = """with input(fields, old_a, old_b, old_direction, old_allowed) as (values (?, ?, ?, ?, ?)),
parts as (
  select coalesce(json_extract(fields, '$.tileAId'), old_a) a,
         coalesce(json_extract(fields, '$.tileBId'), old_b) b,
         coalesce(nullif(json_extract(fields, '$.direction'), 'keep'), old_direction) direction,
         case json_type(fields, '$.allowed')
           when 'true' then 1 when 'false' then 0
           else case json_extract(fields, '$.allowed')
             when 'allow' then 1 when 'forbid' then 0 when 'keep' then old_allowed
             else case when json_extract(fields, '$.allowed') is null then old_allowed end
           end
         end allowed
  from input
)
select case when direction in ('LEFT', 'RIGHT', 'TOP', 'BOTTOM') and allowed is not null
            then json_array(a, b, direction, json(case allowed when 1 then 'true' else 'false' end))
       end from parts"""
with sqlite3.connect(":memory:") as database:
    for case in fixture["cases"]:
        actual = database.execute(query, (json.dumps(case["args"]), *fixture["initial"])).fetchone()[0]
        assert (json.loads(actual) if actual else None) == case["stored"], case
print(f"{len(fixture['cases'])} atomic rule edits agree with SQLite")
