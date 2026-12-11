"""🛤️ Independently compare fault burial fixture statuses with SQLite."""
import csv, sqlite3
from pathlib import Path
root=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any'
fixture=root/'🧪️tests/🧫️fixtures/🛤️fault-burial.tsv'
db=sqlite3.connect(':memory:')
for row in csv.DictReader(fixture.open(),delimiter='\t'):
    actual=db.execute('''SELECT CASE WHEN ? != 'confirmed' THEN 'U' ELSE
      (CASE WHEN CAST(? AS REAL) < 0 OR CAST(? AS REAL) < 0 OR CAST(? AS REAL) < CAST(? AS REAL) THEN 'U' WHEN CAST(? AS REAL) = CAST(? AS REAL) THEN 'I' ELSE 'W' END)
      || (CASE ? WHEN 'reduced' THEN 'I' WHEN 'concern' THEN 'W' ELSE 'U' END) END''',
      (row['basis'],row['selected'],row['practical'],row['selected'],row['practical'],row['selected'],row['practical'],row['friction'])).fetchone()[0]
    assert actual==row['expected'], (row['case'],actual,row['expected'])
print('SQLite agrees with all fault burial evidence vectors')
