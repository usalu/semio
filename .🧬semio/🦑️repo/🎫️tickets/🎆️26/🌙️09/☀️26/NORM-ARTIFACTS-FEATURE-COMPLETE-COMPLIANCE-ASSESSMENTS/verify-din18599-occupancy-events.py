from pathlib import Path
import json, sqlite3

root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🕰change-zone-occupancy-profile'
db = sqlite3.connect(':memory:')
db.execute('create table zones(id text primary key, profile text)')
for case in base.iterdir():
    read = lambda suffix: json.loads((case/f'🔣️.{suffix}.json').read_text())
    before, after, mutation, outcome = (read(x) for x in ('before','after','mutation','outcome'))
    db.execute('delete from zones')
    db.executemany('insert into zones values(?,?)', [(z['id'],z['occupancyProfile']) for z in before['zones']])
    row = db.execute('select profile from zones where id=?',(mutation['zoneId'],)).fetchone()
    expected_status = 'rejected' if row is None else 'no-op' if row[0] == mutation['newOccupancyProfile'] else 'applied'
    assert outcome['status'] == expected_status, case.name
    if expected_status == 'applied': db.execute('update zones set profile=? where id=?',(mutation['newOccupancyProfile'],mutation['zoneId']))
    assert dict(db.execute('select id,profile from zones')) == {z['id']:z['occupancyProfile'] for z in after['zones']}, case.name
print('4 mutation fixtures agree with independent SQLite state transitions')
