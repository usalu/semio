from pathlib import Path
import json, sqlite3

cases = json.loads((Path(__file__).parent / 'din18599-occupancy-preview-cases.json').read_text())
db = sqlite3.connect(':memory:')
for case in cases:
    daily, annual = db.execute("select (julianday('2000-01-01 ' || ?) - julianday('2000-01-01 ' || ?)) * 24, (julianday('2000-01-01 ' || ?) - julianday('2000-01-01 ' || ?)) * 24 * ?", (case['end'], case['start'], case['end'], case['start'], case['days'])).fetchone()
    assert abs(daily - case['hoursPerDay']) < 1e-8 and abs(annual - case['hoursPerYear']) < 1e-6, case['profile']
print(f'{len(cases)} preview occupancy cases match independent SQLite date arithmetic')
