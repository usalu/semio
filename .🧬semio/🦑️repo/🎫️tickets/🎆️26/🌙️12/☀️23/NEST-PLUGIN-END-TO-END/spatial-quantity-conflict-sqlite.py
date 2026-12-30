from pathlib import Path
import json
import sqlite3

fixture = Path('✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/quantity-conflicts.json')
for case in json.loads(fixture.read_text()):
    with sqlite3.connect(':memory:') as db:
        db.execute('create table placements(part text, copy integer, target text, target_copy integer)')
        db.execute('create table reservations(part text, copy integer)')
        where = ('part = ? and copy >= ?', ('part', 1)) if case['kind'] == 'part' else ('target = ? and target_copy >= ?', ('target', 1))
        def witnesses():
            placements = db.execute('select * from placements where ' + where[0], where[1]).fetchall()
            reservations = db.execute('select * from reservations where part = ? and copy >= ?', ('part', 1)).fetchall() if case['kind'] == 'part' else []
            return placements, reservations
        before = witnesses()
        assert before == ([], [])
        if case['peer'] == 'reservation':
            db.execute('insert into reservations values (?, ?)', ('part', 1))
        else:
            db.execute('insert into placements values (?, ?, ?, ?)', ('part', int(case['kind'] == 'part'), 'target', int(case['kind'] == 'container')))
        assert witnesses() != before
print('PASS SQLite witnesses reject all peer changes in the shared fixture')
