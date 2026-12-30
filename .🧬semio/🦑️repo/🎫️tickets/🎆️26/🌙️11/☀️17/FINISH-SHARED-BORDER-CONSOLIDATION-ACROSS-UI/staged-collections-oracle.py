"""🧮️ Check the staged-list fixture against SQLite JSON types and element validation."""
import json
from pathlib import Path
import sqlite3

fixture = Path(
    "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
    "🧪️tests/♿️action-argument-gate/🧫️fixtures/🔣️.json"
)
cases = json.loads(fixture.read_text())["collectionCases"]
with sqlite3.connect(":memory:") as engine:
    for row in cases:
        flag, value = engine.execute("""
            WITH draft AS (SELECT CASE WHEN trim(:text) = '' THEN NULL ELSE :text END AS source),
            checked AS (
                SELECT source, CASE
                   WHEN source IS NULL THEN 0
                   WHEN NOT json_valid(source) THEN 1
                   WHEN json_type(source) <> 'array' THEN 1
                   WHEN EXISTS (SELECT 1 FROM json_each(source) WHERE type <> 'text') THEN 1
                   ELSE 0 END AS invalid
                FROM draft
            )
            SELECT invalid, CASE WHEN NOT invalid THEN source END FROM checked
        """, row).fetchone()
        assert bool(flag) == row.get("invalid", False), row
        assert (json.loads(value) if value is not None else None) == row.get("units"), row
print(f"{len(cases)} staged-list cases matched SQLite JSON validation")
