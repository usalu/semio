import json
from pathlib import Path
import math
import sqlite3

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any") / '🧪️tests/🧫️fixtures/tank-pipe-uls.json'
rows = json.loads(fixture.read_text())
sql = """
WITH minimum AS (
  SELECT CASE WHEN :basis = 'simplified' AND trim(:source) <> ''
    AND :distance > 0 AND :ground >= 0 THEN (:distance * :ground) / 500.0 END AS displacement
), connection AS (
  SELECT displacement, CASE WHEN trim(:source) <> '' AND :applied >= 0
    AND (:basis = 'project' OR :applied >= displacement)
    AND :factor > 0 AND :pipe > 0 AND :connection > 0 THEN :factor * :pipe END AS force
  FROM minimum
)
SELECT displacement, force, CASE WHEN force IS NULL THEN 'unverified'
  WHEN force <= :connection THEN 'pass' ELSE 'fail' END
FROM connection
"""
with sqlite3.connect(':memory:') as db:
    for row in rows:
        result = db.execute(sql, row).fetchone()
        for actual, expected in zip(result[:2], (row['minimum'], row['demand'])):
            if expected is None:
                assert actual is None, (row, result)
            else:
                assert math.isclose(actual, expected, rel_tol=1e-12, abs_tol=0), (row, result)
        assert result[2] == row['status'], (row, result)
print(f'{len(rows)} EN 1998-4 piping ULS vectors passed independent SQLite.')
