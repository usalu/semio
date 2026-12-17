"""🌡️ Verify the neutral single-zone pressure balance vectors with SQLite."""

import csv
import json
import math
import sqlite3
from pathlib import Path

FIXTURE = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any") / "🧬️schema/💡️inferences/⚖️checks/🌀️single-zone-pressure/🔣️.tsv"
QUERY = """
WITH RECURSIVE inputs AS (
 SELECT :rho * :tref / :outside AS re, :rho * :tref / :inside AS ri
), paths AS (
 SELECT json_extract(value,'$[0]') AS h, json_extract(value,'$[1]') AS cp,
        json_extract(value,'$[2]') AS c, json_extract(value,'$[3]') AS n
 FROM json_each(:paths)
), terms AS (
 SELECT 0.5 * re * cp * :wind * :wind + (ri-re) * 9.80665 * h AS p, c, n, re, ri
 FROM paths CROSS JOIN inputs
), bracket(i,lo,hi) AS (
 VALUES(0,-1000000.0,1000000.0)
 UNION ALL
 SELECT i+1, CASE WHEN (SELECT sum(CASE WHEN p>(lo+hi)/2
             THEN re*c*pow(p-(lo+hi)/2,n)
             ELSE -ri*c*pow((lo+hi)/2-p,n) END) FROM terms)+:sup-:exh>0
             THEN (lo+hi)/2 ELSE lo END,
             CASE WHEN (SELECT sum(CASE WHEN p>(lo+hi)/2
             THEN re*c*pow(p-(lo+hi)/2,n)
             ELSE -ri*c*pow((lo+hi)/2-p,n) END) FROM terms)+:sup-:exh>0
             THEN hi ELSE (lo+hi)/2 END
 FROM bracket WHERE i<96
), solved AS (SELECT (lo+hi)/2 AS ref FROM bracket WHERE i=96)
SELECT ref,
       sum(CASE WHEN p>ref THEN c*pow(p-ref,n) ELSE 0 END),
       sum(CASE WHEN p<ref THEN c*pow(ref-p,n) ELSE 0 END),
       sum(CASE WHEN p>ref THEN c*pow(p-ref,n) ELSE 0 END)+:sup/re
FROM terms CROSS JOIN solved
WHERE :outside>0 AND :inside>0
  AND (SELECT max(c) FROM paths)>0
  AND NOT EXISTS(SELECT 1 FROM paths WHERE c<0 OR n<=0 OR n>1)
GROUP BY ref
"""

with FIXTURE.open(encoding="utf-8", newline="") as stream, sqlite3.connect(":memory:") as connection:
    rows = list(csv.DictReader(stream, delimiter="\t"))
    try:
        connection.execute("SELECT pow(2, 2)").fetchone()
    except sqlite3.OperationalError:
        connection.create_function("pow", 2, math.pow, deterministic=True)
    for row in rows:
        paths = [[float(v) for v in item.split(":")] for item in row["paths_height_cp_coefficient_exponent"].split(";")]
        result = connection.execute(QUERY, {
            "rho": 1.2,
            "tref": 293.15,
            "outside": float(row["outside_k"]),
            "inside": float(row["inside_k"]),
            "wind": float(row["site_wind_mps"]),
            "sup": float(row["supply_kg_h"]),
            "exh": float(row["extract_kg_h"]),
            "paths": json.dumps(paths),
        }).fetchone()
        if row["pressure_pa"] == "invalid":
            assert result is None, row["name"]
        else:
            expected = [float(row[key]) for key in ("pressure_pa", "natural_in_m3_h", "natural_out_m3_h", "total_in_m3_h")]
            assert result is not None, row["name"]
            assert all(math.isclose(actual, target, rel_tol=1e-10, abs_tol=1e-10)
                       for actual, target in zip(result, expected)), row["name"]

print(f"Verified {len(rows)} pressure balances with SQLite {sqlite3.sqlite_version}.")
