import json
import sqlite3
from pathlib import Path


rows = json.loads(Path(__file__).with_suffix(".json").read_text())
connection = sqlite3.connect(":memory:")
for row in rows:
    actual = connection.execute(
        "select json_type(:value,'$.selected') in ('text','null') "
        "and not exists (select 1 from json_each(:value) where key <> 'selected')",
        dict(value=json.dumps(row["value"])),
    ).fetchone()[0]
    assert bool(actual) == row["accept"], row
print(f"SQLite matched {len(rows)} test config selection cases")
