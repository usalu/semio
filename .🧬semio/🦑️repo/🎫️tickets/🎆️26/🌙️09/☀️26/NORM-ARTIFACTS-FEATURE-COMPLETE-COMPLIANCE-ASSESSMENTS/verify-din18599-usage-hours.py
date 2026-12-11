"""⏱️ Cross-check sourced profile schedules against SQLite and expose the existing model gap."""
import json
from pathlib import Path
import re
import sqlite3

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
fixture = json.loads((ticket / 'din18599-usage-hours.json').read_text(encoding='utf-8'))
source = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📜️norm-tables/🦀️.rs'
text = source.read_text(encoding='utf-8').split('pub mod din_v_18599_10_fan_hours {', 1)[1].split('}', 1)[0]
values = {name: float(value) for name, value in re.findall(r'pub const (\w+): f64 = ([0-9.]+);', text)}
with sqlite3.connect(':memory:') as db:
    for row in fixture['cases']:
        fan, occupancy = db.execute('select ? * ?, ? * ?', (row['ventilationHoursPerDay'], row['operationDaysPerYear'], row['usageHoursPerDay'], row['usageDaysPerYear'])).fetchone()
        assert fan == row['ventilationHoursPerYear']
        assert occupancy == row['daylightHoursPerYear'] + row['nightHoursPerYear']
        current = values['SCHOOL' if row['profile'] == 8 else 'OFFICE']
        assert current != fan, (row['profile'], current, fan)
        print(f"profile {row['profile']}: published schedule {fan} h/a; generic model {current:g} h/a")
