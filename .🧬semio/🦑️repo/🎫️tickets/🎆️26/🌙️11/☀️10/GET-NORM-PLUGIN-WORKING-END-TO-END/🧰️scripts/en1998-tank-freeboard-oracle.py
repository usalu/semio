import json
from pathlib import Path
import sqlite3

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any") / '🧪️tests/🧫️fixtures/tank-freeboard.json'
rows = json.loads(fixture.read_text())
sql = """
WITH route AS (
  SELECT CASE
    WHEN :scope NOT IN ('mandatory', 'ordinary') OR trim(:source) = ''
      OR :wave IS NULL OR :wave < 0 OR :freeboard IS NULL OR :freeboard < 0 THEN 'basis'
    WHEN :scope = 'mandatory' OR :freeboard >= :wave OR :protection = 'none' THEN 'freeboard'
    WHEN trim(:protection_source) = '' THEN 'basis'
    WHEN :protection IN ('roof', 'spillway') THEN :protection
    WHEN :protection = 'inadequate' THEN 'protection'
    ELSE 'basis' END AS selected
)
SELECT selected, CASE selected
    WHEN 'basis' THEN 'unverified'
    WHEN 'protection' THEN 'fail'
    WHEN 'freeboard' THEN CASE WHEN :wave = 0 THEN 'info' WHEN :freeboard >= :wave THEN 'pass' ELSE 'fail' END
    ELSE 'pass' END
FROM route
"""
with sqlite3.connect(':memory:') as db:
    for row in rows:
        result = db.execute(sql, row).fetchone()
        assert result == (row["route"], row["status"]), (row, result)
print(f'{len(rows)} EN 1998-4 freeboard cases passed independent SQLite.')
