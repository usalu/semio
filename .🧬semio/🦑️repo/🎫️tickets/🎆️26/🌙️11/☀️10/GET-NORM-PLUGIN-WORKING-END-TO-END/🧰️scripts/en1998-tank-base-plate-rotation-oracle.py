from pathlib import Path
import json
import math
import sqlite3
import sys

query = '''
WITH row_data AS (
  SELECT json_extract(value, '$.basis') AS basis,
         trim(json_extract(value, '$.source')) AS source,
         json_extract(value, '$.radius') AS r,
         json_extract(value, '$.separation') AS l,
         json_extract(value, '$.uplift') AS w,
         json_extract(value, '$.capacity') AS capacity,
         trim(json_extract(value, '$.capacity_source')) AS capacity_source
  FROM json_each(:fixture)
), assessment AS (
  SELECT CASE WHEN source <> '' AND basis = 'no-uplift'
                   AND (w IS NULL OR w = 0) AND (l IS NULL OR l = 0)
              THEN 'not-applicable' END AS scope,
         CASE WHEN source <> '' AND r > 0 AND l > 0 AND l < 2 * r AND w > 0
              THEN w * (4 * r - l) / (2 * r * l) END AS demand,
         CASE WHEN basis = 'annex-020' THEN 0.20
              WHEN basis = 'project' AND capacity > 0 AND capacity_source <> '' THEN capacity END AS capacity
  FROM row_data
)
SELECT CASE WHEN scope IS NOT NULL THEN scope WHEN demand IS NULL OR capacity IS NULL THEN 'unverified'
            WHEN capacity - demand > max(demand, capacity) * 8.881784197001252e-16 THEN 'pass' ELSE 'fail' END,
       CASE WHEN demand IS NOT NULL AND capacity IS NOT NULL THEN demand END,
       CASE WHEN demand IS NOT NULL AND capacity IS NOT NULL THEN capacity END
FROM assessment
'''
data = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(':memory:') as db:
    for row in data:
        status, demand, limit = db.execute(query, {'fixture': json.dumps([row])}).fetchone()
        assert status == row['status'], (row['name'], status, demand, limit)
        for actual, expected in ((demand, row['demand']), (limit, row['limit'])):
            if expected is None:
                assert actual is None, (row['name'], actual)
            else:
                assert math.isclose(actual, expected, rel_tol=1e-12), (row['name'], actual, expected)
print(f'SQLite confirmed {len(data)} Annex A.9.5 vectors')
