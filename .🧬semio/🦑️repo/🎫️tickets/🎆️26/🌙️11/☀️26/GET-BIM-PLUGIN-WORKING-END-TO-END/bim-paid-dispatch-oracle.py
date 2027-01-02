import json
import pathlib
import sqlite3

fixture = json.loads(pathlib.Path(__file__).with_name('bim-paid-dispatch.vectors.json').read_text())
for case in fixture['cases']:
    db = sqlite3.connect(':memory:')
    db.executescript('create table live(window text primary key, generation integer); create table lane(window text, generation integer);')
    db.executemany('insert into live values (?, ?)', [(case['oldWindow'], 1), (case['newWindow'], 2)])
    db.execute('insert into lane values (?, ?)', (case['oldWindow'], 1))
    db.execute('delete from live where window = ?', (case['oldWindow'],))
    assert db.execute('select count(*) from lane').fetchone()[0] == 1
    db.execute('delete from lane where window = ? and generation = ?', (case['oldWindow'], 1))
    db.execute('insert into lane select window, generation from live where window = ?', (case['newWindow'],))
    db.execute('delete from lane where window = ? and generation = ?', (case['oldWindow'], 1))
    assert db.execute('select window, generation from lane').fetchone() == (case['newWindow'], 2)
    db.execute('delete from lane where window = ? and generation = ?', (case['newWindow'], 2))
    assert db.execute('select count(*) from lane').fetchone()[0] == 0
    db.close()
print(f"{len(fixture['cases'])} dispatch handoffs matched SQLite")
