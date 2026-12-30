"""🧪 Test exact Replace Hit wire offsets through SQLite JSON inspection."""
import json
from pathlib import Path
import sqlite3

cases = json.loads(Path(__file__).with_name("pdf-find-offset-cases.json").read_text())
db = sqlite3.connect(":memory:")
for arguments, expected in cases:
    actual, = db.execute("""
        WITH argument(kind, value) AS (
            SELECT json_type(:value, '$.y'), json_extract(:value, '$.y')
        )
        SELECT CASE WHEN kind IN ('integer', 'real') AND value BETWEEN 0 AND 4294967295
                         AND value = CAST(value AS INTEGER)
                    THEN CAST(value AS INTEGER) END FROM argument
    """, {"value": json.dumps(arguments)}).fetchone()
    assert actual == expected, arguments
print(f"{len(cases)} offset cases matched")
