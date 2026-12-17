import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
socket = root / '🌎️hub/🏗️bootstrap/🔌️document-socket'
cases = json.loads((socket / '🔒️member-query/📥️capture-frontier.json').read_text())['cases']
wire = json.loads((socket / '📦️original-source/🧪️tests/🔣️wire-refusal.json').read_text())['cases'][0]
db = sqlite3.connect(':memory:')
for row in cases:
    frame = json.loads(json.dumps(wire['client']))
    frontier = frame['OriginalOpen']['frontier']
    frontier.update(document_id=row['document'], head_edit_ordinal=row['head'], head_edit_id=row['edit'], last_commit_seq=row['commit'], chain_hash=[row['hash']] * 32)
    genesis = row['id'] == 'genesis'
    actual = db.execute("select ?='doc' and ?=? and ?=? and ?=? and ?=?", (frontier['document_id'], frontier['head_edit_ordinal'], 0 if genesis else 3, frontier['head_edit_id'], '' if genesis else 'e1', frontier['last_commit_seq'], 0 if genesis else 2, frontier['chain_hash'][0], 0 if genesis else 7)).fetchone()[0]
    assert bool(actual) == row['accepted'], row['id']
    assert wire['server']['OriginalError']['code'] == 'Unavailable'
print(f'{len(cases)} decoded OriginalOpen frontier cases matched the SQLite oracle')
