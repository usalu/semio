from pathlib import Path
import json
import sqlite3

root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/⚖️compliance'
schema = json.loads((base / '🧬️schema/🔣️.json').read_text())
rows = json.loads((base / '📐️quantities-clauses-and-text/🔢️units/🧪️tests/🔬️unit/quantity-kinds.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table expected (unit text primary key, kind text)')
db.executemany('insert into expected values (?, ?)', [('kg/m²', 'MassPerArea'), ('MJ/m²', 'EnergyPerArea'), ('kWh/(Person·a)', 'PowerPerPerson'), ('W/(m³/s)', 'FanPower')])
for row in rows:
    expected = db.execute('select kind from expected where unit = ?', (row['unit'],)).fetchone()
    assert expected == (row['kind'],) and row['kind'] in schema.get('$defs', schema.get('definitions'))['QuantityKind']['enum']
assert len(rows) == db.execute('select count(*) from expected').fetchone()[0]
print(f'{len(rows)} quantity kinds match the independent SQLite mapping and schema')
