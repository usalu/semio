import json, sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name('idle-service-stop-vectors.json').read_text())['cases']
db = sqlite3.connect(':memory:')
db.execute('create table check_state (sample_ok integer, commit_ok integer, same_instance integer)')
for case in cases:
    if case['request'] != 'idle':
        actual = 'legacy'
    else:
        s, c = case.get('status') or {}, case.get('atCommit') or {}
        sample = s.get('verified') is True and s.get('foreground') is True
        commit = c.get('verified') is True and c.get('clients') == 1 and c.get('queue') == 0 and c.get('inFlight') == 0 and c.get('workers') == 0 and c.get('registeredClients') == 0 and c.get('liveGrant') is False
        same = bool(s.get('instance')) and s.get('instance') == c.get('instance')
        db.execute('delete from check_state')
        db.execute('insert into check_state values (?, ?, ?)', (sample, commit, same))
        actual = 'drain' if db.execute('select sample_ok and commit_ok and same_instance from check_state').fetchone()[0] else 'refuse'
    assert actual == case['expected'], (case['name'], actual, case['expected'])
print(f'PASS {len(cases)} neutral idle-stop vectors (SQLite oracle)')
