"""🌗️ Independently compute the two fibre envelopes and catalogue verdicts in SQLite."""
import json
from math import isclose
from pathlib import Path
import sqlite3
import sys

query = """
WITH case_input AS (
    SELECT ? AS basis, trim(?) AS source, ? AS radius, ? AS thickness, ? AS axial,
           ? AS bending, ? AS phase, ? AS elastic_limit, ? AS global_use, trim(?) AS global_source
), terms AS (
    SELECT *, axial * axial + bending * bending AS squares,
           2.0 * axial * bending * cos(radians(phase)) AS interference,
           basis = 'harmonic' AND source <> '' AND radius > thickness AND thickness > 0
           AND axial >= 0 AND bending >= 0 AND phase BETWEEN 0 AND 360 AND elastic_limit >= 0 AS valid
    FROM case_input
), response AS (
    SELECT *, CASE WHEN valid THEN sqrt(max(squares + interference, squares - interference)) END AS peak
    FROM terms
)
SELECT peak,
       CASE WHEN basis = 'outside' THEN json_array('NotApplicable')
            WHEN NOT coalesce(valid, 0) OR peak > elastic_limit THEN json_array('UnverifiedBasis')
            ELSE json_array(
                CASE WHEN peak <= 0.03 THEN 'Pass' ELSE 'Fail' END,
                CASE WHEN peak <= min(0.01, 0.20 * thickness / radius) THEN 'Pass' ELSE 'Fail' END,
                CASE WHEN global_use IS NULL OR global_use < 0 OR global_source = '' THEN 'UnverifiedBasis'
                     WHEN global_use <= 1.0 THEN 'Pass' ELSE 'Fail' END)
            END
FROM response
"""
fields = ("basis", "reference", "radius", "thickness", "axial", "bending", "phase",
          "elastic_limit", "global", "global_source")
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for case in cases:
        peak, verdict = database.execute(query, [case[key] for key in fields]).fetchone()
        assert json.loads(verdict) == case["expected"], (case["name"], verdict)
        expected = case["peak"]
        assert peak is None if expected is None else isclose(peak, expected, abs_tol=1e-14), case["name"]
print(f"{len(cases)} independent SQLite combined strain cases passed")
