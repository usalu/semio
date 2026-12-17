import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
cases = json.loads((root / '🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🔍️resolution/🧪️tests/reuse-cases.json').read_text())
for case in cases:
    db = sqlite3.connect(':memory:')
    db.execute('create table owners(side text, plugin text, generation text, bundle text)')
    db.execute('create table peers(side text, plugin text, program text)')
    for side in ('loaded', 'requested'):
        owner = case[side]
        if owner is None:
            continue
        db.execute('insert into owners values (?, ?, ?, ?)', (side, owner['pluginId'], owner['generationId'], owner['bundleSha256']))
        db.executemany('insert into peers values (?, ?, ?)', [(side, key, value) for key, value in owner['peers'].items()])
    owner_equal = db.execute("select count(*) from owners a join owners b on a.side='loaded' and b.side='requested' and a.plugin=b.plugin and a.generation=b.generation and a.bundle=b.bundle").fetchone()[0] == 1
    left = set(db.execute("select plugin, program from peers where side='loaded'"))
    right = set(db.execute("select plugin, program from peers where side='requested'"))
    assert (owner_equal and left == right) == case['reuse'], case['id']
print(f'SQLite: {len(cases)} exact ownership cases passed')
