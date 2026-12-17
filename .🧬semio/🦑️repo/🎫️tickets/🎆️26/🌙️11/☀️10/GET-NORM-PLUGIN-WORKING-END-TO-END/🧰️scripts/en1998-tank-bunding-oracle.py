import json
from pathlib import Path
import sqlite3

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any") / '🧪️tests/🧫️fixtures/tank-bunding.json'
rows = json.loads(fixture.read_text())
sql = """
WITH facts AS (
  SELECT :scope IN ('single', 'group') AND trim(:layout_source) <> '' AS eligible
)
SELECT CASE
  WHEN NOT eligible THEN 'unverified'
  WHEN :layout = 'none' THEN 'fail'
  WHEN :layout = 'individual' THEN 'pass'
  WHEN :layout = 'shared' AND (:scope = 'single' OR :consequence = 'severe') THEN 'fail'
  WHEN :layout = 'shared' AND :consequence = 'non-severe' THEN 'pass'
  ELSE 'unverified' END,
CASE
  WHEN NOT eligible OR :layout NOT IN ('individual', 'shared') OR trim(:integrity_source) = '' THEN 'unverified'
  WHEN :integrity = 'leak-tight' THEN 'pass'
  WHEN :integrity = 'leakage' THEN 'fail'
  ELSE 'unverified' END
FROM facts
"""
with sqlite3.connect(':memory:') as db:
    for row in rows:
        result = db.execute(sql, row).fetchone()
        assert result == (row["arrangement_status"], row["integrity_status"]), (row, result)
print(f'{len(rows)} EN 1998-4 bunding vectors passed independent SQLite.')
