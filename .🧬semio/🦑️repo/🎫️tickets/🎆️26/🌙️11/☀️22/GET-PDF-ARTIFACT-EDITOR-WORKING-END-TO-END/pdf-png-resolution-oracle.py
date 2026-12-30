"""📏️ Independently check exact PNG output choices at the form and wire boundaries."""
import json
from pathlib import Path
import sqlite3
import sys

query = """
WITH proposed AS (SELECT json_type(?) AS kind, json_extract(?, '$') AS value)
SELECT CASE
  WHEN kind='null' OR kind='text' AND value='' THEN 150
  WHEN kind IN ('integer','real') AND value IN (72,150,300) THEN value
  WHEN kind='text' AND value IN ('72','150','300') THEN CAST(value AS INTEGER)
END,
CASE
  WHEN kind='null' THEN 150
  WHEN kind IN ('integer','real') AND value IN (72,150,300) THEN value
END
FROM proposed
"""
fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for name, argument, authored, replayed in fixture["pngResolution"]:
        encoded = json.dumps(argument)
        assert tuple(db.execute(query, (encoded, encoded)).fetchone()) == (authored, replayed), name
print(f"{len(fixture['pngResolution'])} exact PNG resolution cases passed for both boundaries")
