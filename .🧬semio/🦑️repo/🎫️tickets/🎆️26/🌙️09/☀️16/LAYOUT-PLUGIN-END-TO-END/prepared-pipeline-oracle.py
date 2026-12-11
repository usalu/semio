import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🔨️modules/🖱️ui/🧫️fixtures/🎟️prepared-bounded-pipeline/🔣️.json'
rows = json.loads(fixture.read_text())['turns']
db = sqlite3.connect(':memory:')
db.execute('create table turns (fuel integer, cancelled integer, expected integer)')
db.executemany('insert into turns values (?, ?, ?)', [(r['fuel'], r['cancelled'], r['expected']) for r in rows])
results = db.execute('''
with recursive units(fuel, cancelled, expected, advanced) as (
  select fuel, cancelled, expected, 0 from turns
  union all
  select fuel, cancelled, expected, advanced + 1 from units
  where not cancelled and advanced < 32 and (advanced = 0 or fuel - advanced > 1)
)
select fuel, cancelled, expected, max(advanced) from units group by fuel, cancelled, expected
''').fetchall()
assert all(expected == actual for _, _, expected, actual in results), results
print(results)
