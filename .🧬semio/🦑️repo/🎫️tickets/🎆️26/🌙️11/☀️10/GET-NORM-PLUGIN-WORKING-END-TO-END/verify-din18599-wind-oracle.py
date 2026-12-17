"""💨 Verify the neutral building-associated wind yield vectors with SQLite."""

import csv
import json
import math
import sqlite3
from pathlib import Path

FIXTURE = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any") / "🧬️schema/💡️inferences/⚖️checks/💨️wind-production/🔣️.tsv"
QUERY = """
WITH bounds AS (
  SELECT key AS i, json_extract(value,'$[0]') AS hi, json_extract(value,'$[1]') AS kw
  FROM json_each(:curve)
), bins AS (
  SELECT i, hi, kw, lag(hi,1,0) OVER(ORDER BY i) AS lo, COUNT(*) OVER() AS count
  FROM bounds
), admissible AS (
  SELECT min(CASE WHEN kw < 0 OR kw > :rating OR (i+1=count)<>(hi IS NULL)
    OR (hi IS NOT NULL AND hi <= lo) THEN 0 ELSE 1 END) AS good,
    count(*) AS n
  FROM bins
), climate AS (
  SELECT :speed * pow(:hub / 10.0, :exponent) * 2.0 / sqrt(pi()) AS scale
)
SELECT CASE WHEN :speed < 0 OR :hub <= 0 OR :exponent < 0 OR :rating <= 0 OR :rating > 75
      OR NOT good OR n < 2 THEN NULL
    WHEN :speed = 0 THEN 0.0
    ELSE :days * 24.0 * (SELECT sum(kw * (
      exp(-pow(lo / scale,2)) - CASE WHEN hi IS NULL THEN 0.0 ELSE exp(-pow(hi / scale,2)) END
    )) FROM bins CROSS JOIN climate)
    END
FROM admissible
"""

with FIXTURE.open(encoding="utf-8", newline="") as stream, sqlite3.connect(":memory:") as connection:
    try:
        connection.execute("SELECT sqrt(pi()), exp(0), pow(2, 2)").fetchone()
    except sqlite3.OperationalError:
        connection.create_function("sqrt", 1, math.sqrt, deterministic=True)
        connection.create_function("pi", 0, lambda: math.pi, deterministic=True)
        connection.create_function("exp", 1, math.exp, deterministic=True)
        connection.create_function("pow", 2, math.pow, deterministic=True)
    rows = list(csv.DictReader(stream, delimiter="\t"))
    for row in rows:
        bins = [
            [None if upper == "*" else float(upper), float(power)]
            for upper, power in (pair.split(":") for pair in row["classes_upper_mps_power_kw"].split(";"))
        ]
        result = connection.execute(QUERY, {
            "curve": json.dumps(bins),
            "speed": float(row["speed_10m_mps"]),
            "hub": float(row["hub_m"]),
            "exponent": float(row["exponent"]),
            "days": float(row["days"]),
            "rating": float(row["rated_kw"]),
        }).fetchone()[0]
        if row["expected_kwh"] == "invalid":
            assert result is None, row["name"]
        else:
            assert math.isclose(result, float(row["expected_kwh"]), rel_tol=1e-12, abs_tol=1e-12), row["name"]

print(f"Verified {len(rows)} wind yield vectors with SQLite {sqlite3.sqlite_version}.")
