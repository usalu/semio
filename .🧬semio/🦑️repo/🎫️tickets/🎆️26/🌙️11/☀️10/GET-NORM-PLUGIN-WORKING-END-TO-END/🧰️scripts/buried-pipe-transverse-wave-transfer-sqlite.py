"""🌊️ Check the neutral transverse soil-spring cases with independent SQLite equations."""
import json
from math import isclose, tau
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS basis, trim(?) AS source, ? AS amplitude, ? AS wave_length, ? AS modulus,
           ? AS section_moment, ? AS soil, ? AS fibre, ? AS strain_limit, ? AS slip_limit, ? AS tau
), stiffness AS (
    SELECT *, tau / wave_length AS beta,
           basis = 'linear' AND source <> '' AND amplitude >= 0 AND wave_length > 0
           AND modulus > 0 AND section_moment > 0 AND soil > 0 AND fibre > 0
           AND strain_limit >= 0 AND slip_limit >= 0 AS valid
    FROM inputs
), transfer AS (
    SELECT *, CASE WHEN valid THEN soil / (soil + modulus * section_moment * beta * beta * beta * beta) END AS factor
    FROM stiffness
), curvature AS (
    SELECT *, amplitude * factor * beta * beta AS peak_curvature, amplitude * (1.0 - factor) AS slip
    FROM transfer
), response AS (
    SELECT *, peak_curvature * fibre AS strain FROM curvature
)
SELECT factor, peak_curvature, strain, slip,
       CASE WHEN basis = 'outside' THEN 'outside'
            WHEN NOT coalesce(valid, 0) THEN 'unconfirmed'
            WHEN strain > strain_limit OR slip > slip_limit THEN 'outside-linear-range'
            ELSE 'response' END,
       CASE WHEN basis = 'outside' THEN 'NotApplicable'
            WHEN NOT coalesce(valid, 0) OR strain > strain_limit OR slip > slip_limit THEN 'UnverifiedBasis'
            ELSE 'Info' END
FROM response
"""
cases = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(":memory:") as database:
    for case in cases:
        fields = ("basis", "reference", "amplitude", "wavelength", "modulus", "section_moment", "soil",
                  "fibre_distance", "strain_limit", "slip_limit")
        args = [float(case[key]) if isinstance(case[key], (int, float)) else case[key] for key in fields]
        ratio, curvature, strain, slip, key, status = database.execute(query, [*args, tau]).fetchone()
        assert (key, status) == (case["key"], case["status"]), (case["name"], key, status)
        for actual, field in zip((ratio, curvature, strain, slip), ("transfer", "curvature", "strain", "slip")):
            expected = case[field]
            assert actual is None if expected is None else isclose(actual, expected, abs_tol=1e-12), case["name"]
print(f"{len(cases)} independent SQLite transverse soil-spring cases passed")
