"""🧾 Compare pipeline limit state routes with a neutral SQLite decision table."""
import json
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS scope, trim(?) AS source, ? AS hazard, ? AS ultimate,
           trim(?) AS ultimate_source, ? AS route, ? AS damage
), admissible AS (
    SELECT *, scope = 'buried' AND source <> '' AND hazard IN ('wave','permanent','combined') AS qualified
    FROM inputs
), ultimate_findings(result, status) AS (
    VALUES ('met','Info'), ('not-met','Fail')
), damage_findings(result, status) AS (
    VALUES ('integrity','Info'), ('supply','Info'), ('neither','Fail')
)
SELECT CASE WHEN scope = 'outside' THEN 'NotApplicable'
            WHEN qualified THEN coalesce(u.status,'UnverifiedBasis')
            ELSE 'UnverifiedBasis' END,
       CASE WHEN qualified THEN CASE WHEN route = 'by-uls' THEN 'dls-by-uls' ELSE 'dls' END END,
       CASE WHEN qualified THEN
            CASE WHEN route = 'by-uls' AND hazard = 'permanent' AND u.status = 'Info' THEN 'Info'
                 WHEN route = 'by-uls' THEN 'UnverifiedBasis'
                 ELSE coalesce(d.status,'UnverifiedBasis') END END
FROM admissible
LEFT JOIN ultimate_findings u ON ultimate_source <> '' AND u.result = ultimate
LEFT JOIN damage_findings d ON route = 'separate' AND d.result = damage
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for case in cases:
        fields = ("scope", "reference", "hazard", "ultimate", "ultimate_source", "route", "damage")
        args = [case[field] for field in fields]
        observed = database.execute(query, args).fetchone()
        assert observed == (case["first"], case["damage_key"], case["damage_status"]), (case["name"], observed)
print(f"{len(cases)} independent SQLite buried pipeline limit state cases passed")
