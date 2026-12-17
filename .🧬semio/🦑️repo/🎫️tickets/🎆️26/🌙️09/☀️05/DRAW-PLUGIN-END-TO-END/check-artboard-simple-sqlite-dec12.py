#!/usr/bin/env python3
"""📐 Independently computes the translation-only fixture extent with SQLite."""
import json
import sqlite3
from pathlib import Path

case = json.loads((Path(__file__).parent / "artboard-simple-cases.json").read_text())
with sqlite3.connect(":memory:") as db:
    actual = db.execute("""select max(coalesce(json_extract(value,'$.rect.x'),0)+coalesce(json_extract(value,'$.rect.width'),json_extract(value,'$.width'))+json_extract(value,'$.transform.x')),
        max(coalesce(json_extract(value,'$.rect.y'),0)+coalesce(json_extract(value,'$.rect.height'),json_extract(value,'$.height'))+json_extract(value,'$.transform.y'))
        from json_each(?,'$.layers')""", (json.dumps(case["document"]),)).fetchone()
assert list(actual) == case["expected"], actual
print("SQLite artboard extent:", actual)
