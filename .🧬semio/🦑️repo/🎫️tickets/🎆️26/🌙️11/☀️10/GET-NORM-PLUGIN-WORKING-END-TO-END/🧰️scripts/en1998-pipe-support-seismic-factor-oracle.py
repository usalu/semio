from pathlib import Path
import json
import sqlite3
import sys

query = '''
WITH pipe AS (
  SELECT CASE WHEN :scope = 'welded' AND trim(:source) <> ''
                    AND :radius > :thickness AND :thickness > 0
                   THEN CASE WHEN :radius < 50 * :thickness THEN 3.0
                             WHEN :radius < 100 * :thickness THEN 2.0 ELSE 1.5 END END AS max_q
), support AS (
  SELECT max_q, CASE WHEN :q >= 1 AND :q <= max_q THEN (:q + 1) / 2.0 END AS factor
  FROM pipe
), verdict AS (
  SELECT max_q, factor, CASE WHEN :resistance >= 0 AND :force >= 0 THEN factor * :force END AS demand
  FROM support
)
SELECT max_q, factor, demand,
       CASE WHEN max_q IS NULL OR :q IS NULL OR :q < 1 THEN 'unverified'
            WHEN factor IS NULL THEN 'fail' ELSE 'pass' END,
       CASE WHEN demand IS NULL THEN 'unverified'
            WHEN demand <= :resistance THEN 'pass' ELSE 'fail' END
FROM verdict
'''
rows = json.loads(Path(sys.argv[1]).read_text())
keys = ('max_q', 'amplification', 'amplified_force', 'pipe_status', 'support_status')
with sqlite3.connect(':memory:') as db:
    for row in rows:
        result = db.execute(query, row).fetchone()
        assert result == tuple(row[key] for key in keys), (row['name'], result)
print(f'SQLite confirmed {len(rows)} pipeline and support cases')
