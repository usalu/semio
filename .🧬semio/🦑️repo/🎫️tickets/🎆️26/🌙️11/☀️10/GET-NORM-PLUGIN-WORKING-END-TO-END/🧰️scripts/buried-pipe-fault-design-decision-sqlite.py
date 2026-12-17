"""🪨️ Verify the neutral fault crossing decision routes with SQLite."""
import json
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS scope, trim(?) AS source, ? AS decision,
        trim(?) AS cost, trim(?) AS activity, trim(?) AS rupture, trim(?) AS environment, trim(?) AS other
), evidence(position, key, value) AS (
    SELECT 1, 'cost', cost FROM inputs
    UNION ALL SELECT 2, 'activity', activity FROM inputs
    UNION ALL SELECT 3, 'rupture', rupture FROM inputs
    UNION ALL SELECT 4, 'environment', environment FROM inputs
    UNION ALL SELECT 5, 'other', other FROM inputs
), missing AS (
    SELECT coalesce(group_concat(key, ','), '') AS keys
    FROM (SELECT key FROM evidence WHERE value = '' ORDER BY position)
), outcomes AS (
    SELECT *, scope = 'potentially-active' AND source <> '' AS qualified FROM inputs, missing
)
SELECT CASE WHEN scope = 'outside' THEN 'outside'
            WHEN qualified AND keys = '' AND decision IN ('special','ordinary') THEN decision
            ELSE 'unconfirmed' END,
       CASE WHEN scope = 'outside' THEN 'NotApplicable'
            WHEN qualified AND keys = '' AND decision IN ('special','ordinary') THEN 'Info'
            ELSE 'UnverifiedBasis' END,
       CASE WHEN qualified THEN keys END
FROM outcomes
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for case in cases:
        fields = ("scope", "reference", "decision", "cost", "activity", "rupture", "environment", "other")
        args = [case[field] for field in fields]
        observed = database.execute(query, args).fetchone()
        assert observed == (case["key"], case["status"], case["missing"]), (case["name"], observed)
print(f"{len(cases)} independent SQLite fault crossing decision cases passed")
