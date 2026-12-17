"""🔬 Evaluate the native broker pressure sequence with SQLite."""
import json
from pathlib import Path
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🔣️stall.json")
samples = json.loads(fixture.read_bytes())["pressure"]
with sqlite3.connect(":memory:") as db:
    actual = db.execute(
        """
        SELECT level, held IS NULL AS running, held
        FROM (
            SELECT key, json_extract(value, '$.level') AS level,
                   CASE
                     WHEN json_extract(value, '$.level') = 'danger'
                     OR (json_extract(value, '$.level') = 'guard'
                         AND json_array_length(value, '$.suspended') > 0)
                     OR (json_extract(value, '$.level') IS NULL AND key > 0)
                     THEN 'warden'
                     WHEN json_extract(value, '$.swapOutMegabytesPerSecond') > 64
                     THEN 'swap'
                   END AS held
            FROM json_each(?)
        )
        ORDER BY key
        """,
        (json.dumps(samples),),
    ).fetchall()
assert actual == [(row["level"], row["running"], row["held"]) for row in samples], actual
print(json.dumps(actual))
