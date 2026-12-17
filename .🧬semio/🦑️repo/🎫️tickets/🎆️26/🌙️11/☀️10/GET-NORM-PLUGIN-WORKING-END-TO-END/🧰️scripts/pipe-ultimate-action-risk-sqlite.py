"""⚖️ Independently verify the pipeline ultimate action evidence decision table with SQLite."""
import json
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS scope, trim(?) AS source, trim(?) AS rupture, trim(?) AS remoteness,
           trim(?) AS population, ? AS environment, trim(?) AS environment_source,
           trim(?) AS environment_risk, trim(?) AS action_source
), assessment AS (
    SELECT *,
        scope IN ('above-ground','buried') AND source <> '' AS qualified,
        environment_source <> '' AND (
            environment = 'not-sensitive' OR (environment = 'sensitive' AND environment_risk <> '')
        ) AS environmental_evidence
    FROM inputs
), missing_inputs(seq, field) AS (
    SELECT 1, 'rupture' FROM assessment WHERE rupture = ''
    UNION ALL SELECT 2, 'remoteness' FROM assessment WHERE remoteness = ''
    UNION ALL SELECT 3, 'population' FROM assessment WHERE population = ''
    UNION ALL SELECT 4, 'environment' FROM assessment WHERE NOT environmental_evidence
), missing AS (
    SELECT coalesce(group_concat(field, ','), '') AS fields
    FROM (SELECT field FROM missing_inputs ORDER BY seq)
)
SELECT CASE WHEN scope = 'outside' THEN 'outside'
            WHEN qualified AND fields = '' AND action_source <> '' THEN 'action' ELSE 'unconfirmed' END,
       CASE WHEN scope = 'outside' THEN 'NotApplicable'
            WHEN qualified AND fields = '' AND action_source <> '' THEN 'Info' ELSE 'UnverifiedBasis' END,
       CASE WHEN qualified THEN CASE WHEN environmental_evidence THEN 'Info' ELSE 'UnverifiedBasis' END END,
       CASE WHEN qualified THEN fields END
FROM assessment, missing
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for case in cases:
        fields = ("scope", "reference", "rupture", "remoteness", "population", "environment",
                  "environment_source", "environment_risk", "action")
        result = database.execute(query, [case[field] for field in fields]).fetchone()
        expected = tuple(case[field] for field in ("key", "status", "environment_status", "missing"))
        assert result == expected, (case["name"], result, expected)
print(f"{len(cases)} independent SQLite pipeline ultimate action evidence cases passed")
