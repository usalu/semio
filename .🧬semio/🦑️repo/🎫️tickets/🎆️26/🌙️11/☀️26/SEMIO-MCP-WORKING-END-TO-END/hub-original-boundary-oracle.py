import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
path = root / '🌎️hub/🏗️bootstrap/🔌️document-socket/📦️original-source/🧪️tests/🔣️wire-refusal.json'
data = json.loads(path.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table frames (client text, server text)')
db.executemany('insert into frames values (?, ?)', [(json.dumps(r['client']), json.dumps(r['server'])) for r in data['cases']])
for client, server in db.execute('select client, server from frames'):
    tag, message = next(iter(json.loads(client).items()))
    expected = db.execute("select json_object('OriginalError', json_object('request_id', ?, 'code', case when ? = 'OriginalOpen' then 'Unavailable' else 'InvalidRequest' end))", (message['request_id'], tag)).fetchone()[0]
    assert json.loads(server) == json.loads(expected)
invalid = data['invalid']
assert invalid[3]['OriginalRead']['length'] == 16385
assert set(invalid[4]['OriginalCancel']) != {'request_id'}
assert len(invalid[5]['OriginalOpen']['frontier']['chain_hash']) == 31
assert len(data['cases']) == 7
print('SQLite JSON: seven real-wire refusal vectors and three added malformed bounds passed')
