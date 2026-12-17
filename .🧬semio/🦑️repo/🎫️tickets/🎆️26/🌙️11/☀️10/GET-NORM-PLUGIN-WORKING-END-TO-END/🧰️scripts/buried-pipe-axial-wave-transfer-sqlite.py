"""🌊️ Compare the axial soil-spring response with an independent SQLite form."""
import json
from math import isclose, tau
from pathlib import Path
import sqlite3
import sys

query = """
WITH inputs AS (
    SELECT ? AS basis, trim(?) AS source, ? AS amplitude, ? AS wave_length, ? AS rigidity,
           ? AS soil, ? AS strain_limit, ? AS slip_limit, ? AS tau
), stiffness AS (
    SELECT *, tau / wave_length AS beta,
           basis = 'linear' AND source <> '' AND amplitude >= 0 AND wave_length > 0
           AND rigidity > 0 AND soil > 0 AND strain_limit >= 0 AND slip_limit >= 0 AS valid
    FROM inputs
), transfer AS (
    SELECT *, CASE WHEN valid THEN soil / (soil + rigidity * beta * beta) END AS factor
    FROM stiffness
), response AS (
    SELECT *, amplitude * factor * beta AS strain, amplitude * (1.0 - factor) AS slip
    FROM transfer
)
SELECT factor, strain, slip,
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
        fields = ("basis", "reference", "amplitude", "wavelength", "rigidity", "soil", "strain_limit", "slip_limit")
        args = [float(case[key]) if isinstance(case[key], (int, float)) else case[key] for key in fields]
        transfer, strain, slip, key, status = database.execute(query, [*args, tau]).fetchone()
        assert (key, status) == (case["key"], case["status"]), (case["name"], key, status)
        for actual, expected in zip((transfer, strain, slip), (case["transfer"], case["strain"], case["slip"])):
            assert actual is None if expected is None else isclose(actual, expected, abs_tol=1e-12), case["name"]
print(f"{len(cases)} independent SQLite axial soil-spring cases passed")
