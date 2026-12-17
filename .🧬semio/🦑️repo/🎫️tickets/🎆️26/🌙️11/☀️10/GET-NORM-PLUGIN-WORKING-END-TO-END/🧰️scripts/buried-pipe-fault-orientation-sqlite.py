"""🧭️ Compare the committed crossing cases with independent SQLite relational rules."""
import json
import sqlite3
import sys
from pathlib import Path

cases = json.loads(Path(sys.argv[1]).read_text())
query = """
WITH inputs AS (
    SELECT ? AS scope, trim(?) AS source, ? AS axial, ? AS bending, ? AS compression
), rules(axial, bending, compression, finding, status) AS (
    VALUES ('tension','at-most-moderate',NULL,'tension','Info'),
           ('tension','more-than-moderate',NULL,'bending','Warning'),
           ('compression',NULL,'within','compression','Warning'),
           ('compression',NULL,'above','local-instability','Warning')
)
SELECT coalesce(finding, 'unconfirmed'), coalesce(status, 'UnverifiedBasis')
FROM inputs
LEFT JOIN rules
    ON scope = 'crossing' AND source <> '' AND rules.axial = inputs.axial
    AND (rules.bending IS NULL OR rules.bending = inputs.bending)
    AND (rules.compression IS NULL OR rules.compression = inputs.compression)
WHERE scope <> 'outside'
UNION ALL
SELECT 'outside', 'NotApplicable' FROM inputs WHERE scope = 'outside'
"""
with sqlite3.connect(":memory:") as database:
    for case in cases:
        args = [case[field] for field in ("scope", "reference", "axial", "bending", "compression")]
        assert database.execute(query, args).fetchall() == [(case["key"], case["status"])], case["name"]
print(f"{len(cases)} independent SQLite fault crossing deformation cases passed")
