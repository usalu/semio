from pathlib import Path
import json
import sqlite3
import sys

query = '''
SELECT CASE WHEN :anchorage NOT IN ('anchored', 'unanchored')
                 OR '' IN (trim(:location), trim(:analysis), trim(:criteria)) THEN 'unverified'
            WHEN 'deficient' IN (:stress, :strain) THEN 'fail'
            WHEN :stress = 'acceptable' AND :strain = 'acceptable' THEN 'pass'
            ELSE 'unverified' END
'''
rows = json.loads(Path(sys.argv[1]).read_text())
with sqlite3.connect(':memory:') as db:
    for row in rows:
        result, = db.execute(query, row).fetchone()
        assert result == row['status'], (row['name'], result, row['status'])
print(f'SQLite confirmed {len(rows)} matched corner assessment cases')
