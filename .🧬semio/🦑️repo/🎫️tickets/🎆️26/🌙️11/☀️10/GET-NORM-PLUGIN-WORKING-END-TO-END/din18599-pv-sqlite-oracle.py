from pathlib import Path
import csv
import math
import sqlite3

root = Path(__file__).resolve().parents[7] / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any'
db = sqlite3.connect(':memory:')
db.execute('create table vectors (area real, cell text, year integer, expected real)')
fixture = root / '🧬️schema/🧪️tests/⚖️compliance/🧫️fixtures/☀️pv-peak.tsv'
with fixture.open() as stream:
    for row in csv.DictReader(stream, delimiter='\t'):
        area = float(row['area_m2'])
        if math.isfinite(area) and row['expected_mean_kw'] != 'invalid':
            db.execute('insert into vectors values (?, ?, ?, ?)', (area, row['cell'], int(row['year']), float(row['expected_mean_kw'])))
rows = db.execute("select area * 0.9 * case when cell = 'mono' and year <= 2016 then 0.135 when cell = 'mono' then 0.182 when year <= 2016 then 0.125 else 0.166 end, expected from vectors").fetchall()
assert rows and all(math.isclose(actual, expected, rel_tol=1e-14) for actual, expected in rows)
print(f'{len(rows)} photovoltaic peak vectors agree with SQLite')
