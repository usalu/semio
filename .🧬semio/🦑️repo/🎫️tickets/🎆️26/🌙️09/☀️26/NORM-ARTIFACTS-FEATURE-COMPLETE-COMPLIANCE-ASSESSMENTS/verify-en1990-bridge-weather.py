from pathlib import Path
import csv
import sqlite3

root = next(p for p in Path(__file__).resolve().parents if p.name == 'semio')
fixture = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🔣️bridge-weather.tsv'
with fixture.open() as file:
    rows = list(csv.DictReader(file, delimiter='\t'))
db = sqlite3.connect(':memory:')
db.execute('create table actions (annex text, action text, value real)')
for row in rows:
    for key in ('wind', 'thermal'):
        db.execute('insert into actions values (?, ?, ?)', (row['annex'], key, float(row[key])))
for row in rows:
    count = db.execute('select count(*) from actions where annex = ? and value > 0 and action in (?, ?)', (row['annex'], 'wind', 'thermal')).fetchone()[0]
    assert (count == 2) == (row['retainTogether'] == 'true'), row
print(f'{len(rows)} bridge weather fixtures agree with SQLite')
