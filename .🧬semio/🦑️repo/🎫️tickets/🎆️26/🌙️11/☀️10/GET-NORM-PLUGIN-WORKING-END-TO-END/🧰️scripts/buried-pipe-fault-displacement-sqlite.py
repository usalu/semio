"""📐️ Check projected fault ground movements with SQLite vector rotation."""
from math import cos, isclose, radians, sin
import json
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS basis, trim(?) AS source, ? AS x, ? AS y, ? AS z, ? AS heading, ? AS incline
), rotation AS (
    SELECT basis, x, y, z, radians(heading) AS h, radians(incline) AS i,
        basis = 'rigid' AND source <> '' AND x IS NOT NULL AND y IS NOT NULL AND z IS NOT NULL
            AND heading BETWEEN 0.0 AND 360.0 AND incline BETWEEN -90.0 AND 90.0 AS valid
    FROM inputs
), horizontal AS (
    SELECT basis, valid, i, z,
        x * cos(h) + y * sin(h) AS aligned,
        y * cos(h) - x * sin(h) AS side
    FROM rotation
)
SELECT CASE WHEN valid THEN aligned * cos(i) + z * sin(i) END,
       CASE WHEN valid THEN side END,
       CASE WHEN valid THEN z * cos(i) - aligned * sin(i) END,
       CASE WHEN basis = 'outside' THEN 'NotApplicable'
            WHEN valid THEN 'Info' ELSE 'UnverifiedBasis' END
FROM horizontal
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for function in (radians, sin, cos):
        database.create_function(
            function.__name__, 1,
            lambda value, fn=function: None if value is None else fn(value),
        )
    for case in cases:
        args = [case[key] for key in ("basis", "reference", "x", "y", "z", "heading", "inclination")]
        axial, side, normal, status = database.execute(query, args).fetchone()
        assert status == case["status"], case["name"]
        for actual, expected in zip((axial, side, normal), (case["axial"], case["side"], case["normal"])):
            assert actual is None if expected is None else isclose(actual, expected, abs_tol=1e-12), case["name"]
print(f"{len(cases)} independent SQLite fault displacement cases passed")
