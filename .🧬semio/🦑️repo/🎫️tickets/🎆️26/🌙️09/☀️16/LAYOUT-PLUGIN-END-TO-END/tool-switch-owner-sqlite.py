"""🔎 Independently evaluates the Drawing activation fixture with SQLite."""

import json
from pathlib import Path
import sqlite3

fixture = Path(__file__).with_name("tool-switch-owner.json").read_text(encoding="utf-8")
rows = json.loads(fixture)

with sqlite3.connect(":memory:") as db:
    actual = db.execute(
        """
        WITH RECURSIVE input AS (
          SELECT CAST(key AS integer) AS position,
                 json_extract(value, '$.window') AS window,
                 json_extract(value, '$.tool') AS tool,
                 json_extract(value, '$.utility') AS utility,
                 json_extract(value, '$.funded') AS funded,
                 COALESCE(json_extract(value, '$.reset'), 0) AS reset
          FROM json_each(?)
        ), states(position, has_child) AS (
          SELECT -1, 1
          UNION ALL
          SELECT input.position,
                 (states.has_child OR input.reset)
                   AND (COALESCE(input.window, 'blueprint') <> 'blueprint'
                        OR NOT input.funded
                        OR (input.tool IS 'shapeRect' AND input.utility IS NOT 'pan'))
          FROM input JOIN states ON input.position = states.position + 1
        )
        SELECT has_child FROM states WHERE position >= 0 ORDER BY position
        """,
        (fixture,),
    ).fetchall()

expected = [(int(row["active"]),) for row in rows]
assert actual == expected, (actual, expected)
print(f"SQLite independently matched {len(expected)} Drawing activation cases")
