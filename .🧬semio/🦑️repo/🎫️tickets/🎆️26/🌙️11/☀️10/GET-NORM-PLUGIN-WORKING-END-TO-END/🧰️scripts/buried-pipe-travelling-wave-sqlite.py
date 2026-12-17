"""🌊️ Check the neutral Annex B pipeline wave cases with SQLite."""
from math import isclose
import json
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS basis, trim(?) AS source, ? AS v, ? AS c_l, ? AS a, ? AS c_t
), qualified AS (
    SELECT *, basis = 'annex-b' AND source <> '' AND v >= 0 AND a >= 0 AND c_l > 0 AND c_t > 0 AS valid
    FROM inputs
)
SELECT CASE WHEN valid THEN v / c_l END,
       CASE WHEN valid THEN a / (c_t * c_t) END,
       CASE WHEN basis = 'outside' THEN 'NotApplicable'
            WHEN valid THEN 'Info' ELSE 'UnverifiedBasis' END
FROM qualified
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for case in cases:
        args = [case[key] for key in ("basis", "reference", "velocity", "long_speed", "acceleration", "trans_speed")]
        args = [float(value) if isinstance(value, (int, float)) else value for value in args]
        strain, curvature, status = database.execute(query, args).fetchone()
        assert status == case["status"], case["name"]
        for actual, expected in ((strain, case["strain"]), (curvature, case["curvature"])):
            assert actual is None if expected is None else isclose(actual, expected), case["name"]
print(f"{len(cases)} independent SQLite travelling wave cases passed")
