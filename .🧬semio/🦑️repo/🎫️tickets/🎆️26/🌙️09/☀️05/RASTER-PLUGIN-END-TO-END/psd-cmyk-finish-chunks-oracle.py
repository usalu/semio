import sqlite3
from pathlib import Path

fixture = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/cmyk-finish-chunks.txt')
db = sqlite3.connect(':memory:')
db.execute('create table sample (plate integer, position integer, value integer, primary key (plate, position))')
for line in fixture.read_text().splitlines():
    sample, encoded, expected, budget, calls = line.split('|')
    sample, budget = int(sample), int(budget)
    planes = [bytes.fromhex(value) for value in encoded.split(',')]
    expected = [bytes.fromhex(value) for value in expected.split(',')]
    db.execute('delete from sample')
    for plate, plane in enumerate(planes):
        db.executemany('insert into sample values (?, ?, ?)', [(plate, i // sample, int.from_bytes(plane[i:i+sample], 'big')) for i in range(0, len(plane), sample)])
    maximum = (1 << (sample * 8)) - 1
    got = []
    for plate in range(3):
        rows = db.execute('select cast((a.value*b.value + ?)/? as integer) from sample a join sample b on a.position=b.position and b.plate=3 where a.plate=? order by a.position', (maximum // 2, maximum, plate)).fetchall()
        got.append(b''.join(value.to_bytes(sample, 'big') for (value,) in rows))
    assert got == expected
    assert 3 * ((len(planes[0]) // sample + budget - 1) // budget) == int(calls)
print('SQLite CMYK vectors and chunk counts passed')
