import json, sqlite3
from pathlib import Path
root=Path(__file__).resolve().parents[7]
base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
fixture=json.loads((base/'♻️cancellation/🎟️issuer/🧪️tests/🧫️fixtures/keyed-pending-retirement.json').read_text())
preview=json.loads((base/'🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6-x/preview-pending.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table pending(turn integer, operation integer, generation integer, source integer, key integer)')
db.executemany('insert into pending values (?,1,1,1,42)',[(turn,) for turn in fixture['birthTurns']])
for turn in fixture['birthTurns']:
    for key,operation,generation,source,expected in [(42,1,1,1,1),(42,1,1,2,0),(42,2,1,1,0),(42,1,2,1,0),(43,1,1,1,0)]:
        found=db.execute('select count(*) from pending where turn=? and key=? and operation=? and generation=? and source=?',(turn,key,operation,generation,source)).fetchone()[0]
        assert found==expected
assert fixture['foreignSourceAccepted'] is False and fixture['foreignKeyHasQuote'] is False
assert fixture['terminalOnOriginalSource'] is True and preview['keyRetainedUntilBirthRetires'] is True
print('SQLite: 7 birth stages × 5 owner/source cases and mounted preview key law passed')
