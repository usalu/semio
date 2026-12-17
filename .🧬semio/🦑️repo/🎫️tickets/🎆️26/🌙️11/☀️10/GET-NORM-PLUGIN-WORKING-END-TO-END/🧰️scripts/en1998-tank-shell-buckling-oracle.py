from pathlib import Path
import json
import math
import sqlite3
import sys

query = '''WITH input AS (
  SELECT json_extract(value, '$.radius') AS radius,
         json_extract(value, '$.thickness') AS thickness,
         json_extract(value, '$.modulus') AS modulus,
         json_extract(value, '$.yield_stress') AS fy,
         json_extract(value, '$.min_pressure') AS p_min,
         json_extract(value, '$.max_pressure') AS p_max,
         CASE json_extract(value, '$.quality')
           WHEN 'normal' THEN 1.0 WHEN 'quality' THEN 1.5 WHEN 'very-high' THEN 2.5
         END AS fabrication,
         json_extract(value, '$.elastic_demand') AS elastic_demand,
         json_extract(value, '$.plastic_demand') AS plastic_demand
  FROM json_each(:fixture)
), shell AS (
  SELECT *, radius / thickness AS rs, 0.6 * modulus * thickness / radius AS critical
  FROM input
  WHERE radius > 0 AND thickness > 0 AND thickness < radius AND modulus > 0
    AND fy > 0 AND p_min >= 0 AND p_max >= p_min
), imperfections AS (
  SELECT *, 1.24 * 0.06 * sqrt(rs) / fabrication AS amplitude,
         p_min * rs / critical AS pressure, p_max * rs / fy AS hoop, rs / 400.0 AS r
  FROM shell
), slenderness AS (
  SELECT *, (1 - amplitude * (sqrt(1 + 2 / amplitude) - 1)) * critical AS imperfect
  FROM imperfections
), resistance AS (
  SELECT *, CASE WHEN fy < 2 * imperfect THEN fy * (1 - fy / imperfect / 4)
                 ELSE imperfect END AS zero_pressure
  FROM slenderness
)
SELECT CASE WHEN pressure < 5 AND elastic_demand >= 0 THEN 0.19 * critical
       + 0.81 * critical * sqrt(1 - pow(1 - pressure / 5, 2) * pow(1 - zero_pressure / critical, 2)) END,
       CASE WHEN hoop <= 1 AND plastic_demand >= 0 THEN
       critical * (1 - hoop * hoop) * (1 - 1 / (1.12 + pow(r, 1.15))) * (r + fy / 250000000.0) / (r + 1) END
FROM resistance
'''
data = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(':memory:') as db:
    for row in data:
        limits = db.execute(query, {'fixture': json.dumps([row])}).fetchone() or (None, None)
        for prefix, limit in zip(('elastic', 'plastic'), limits):
            actual = 'unverified' if limit is None else 'pass' if row[prefix + '_demand'] <= limit else 'fail'
            assert actual == row[prefix + '_status'], (row['name'], prefix, actual, limit)
            expected = row.get(prefix + '_limit')
            assert (limit is None and expected is None) or (
                limit is not None and expected is not None and math.isclose(limit, expected, rel_tol=1e-12)
            ), (row['name'], prefix, limit, expected)
print(f'SQLite confirmed {len(data)} vectors and both pressure-specific limits')
