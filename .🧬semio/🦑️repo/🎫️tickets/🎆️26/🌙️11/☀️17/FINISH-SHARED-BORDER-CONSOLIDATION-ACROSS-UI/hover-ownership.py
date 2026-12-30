from pathlib import Path
import json
import sqlite3

fixture = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧪️tests/🖱️world3d-interaction/hover-ownership.json')
with sqlite3.connect(':memory:') as db:
    rows = db.execute('''
        select json_extract(value, '$.name'),
               case when
                 (case when json_type(value, '$.utility') is null
                       then json_extract(value, '$.overlay')
                       else json_extract(value, '$.utility') end) in ('brush', 'volumeBrush')
                 then json_extract(value, '$.hover') end,
               json_extract(value, '$.expected')
          from json_each(?)
    ''', (fixture.read_text(),)).fetchall()
for name, actual, expected in rows:
    assert actual == expected, (name, actual, expected)
print(f'{len(rows)} window hover cases passed')

order = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🎛️view-state-effects/🧪️tests/tool-answer-order.json')
with sqlite3.connect(':memory:') as db:
    changed = db.execute('''
        select json_extract(value, '$.name'),
               not (json_extract(value, '$.scope') = 'same'
                    and coalesce(json_extract(value, '$.answer') < json_extract(value, '$.choice'), 0)),
               json_extract(value, '$.changed')
          from json_each(?)
    ''', (order.read_text(),)).fetchall()
for name, actual, expected in changed:
    assert actual == expected, (name, actual, expected)
print(f'{len(changed)} app tool ordering cases passed')
