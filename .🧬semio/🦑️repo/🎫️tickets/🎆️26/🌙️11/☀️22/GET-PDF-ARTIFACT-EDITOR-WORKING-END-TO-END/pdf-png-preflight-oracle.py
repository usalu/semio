"""📐️ Compare the PNG preflight budget to the rendered integer grid."""
import json
from pathlib import Path
import sqlite3
import sys

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
query = """
WITH scaled AS (SELECT ?1 * ?3 / 72.0 AS width, ?2 * ?3 / 72.0 AS height)
SELECT width * height <= 40000000,
       CAST(MAX(1, ROUND(width)) AS INTEGER) * CAST(MAX(1, ROUND(height)) AS INTEGER) <= 40000000
FROM scaled
"""
with sqlite3.connect(":memory:") as db:
    controls = fixture["pngPreflight"]
    old_false_positives = []
    for name, width, height, dpi, allowed in controls:
        prior, exact = db.execute(query, (width, height, dpi)).fetchone()
        assert bool(exact) == allowed, (name, exact)
        if prior and not exact:
            old_false_positives.append(name)
assert len(old_false_positives) == 3, old_false_positives
print(f"{len(controls)} exact pixel-budget controls passed; previous formula admitted {len(old_false_positives)} oversize pages")
