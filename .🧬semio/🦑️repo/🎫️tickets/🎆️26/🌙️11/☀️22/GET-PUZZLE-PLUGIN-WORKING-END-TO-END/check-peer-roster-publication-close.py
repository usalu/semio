"""🧾️ Independently replay the publication close contract with SQLite."""
from pathlib import Path
import json
import sqlite3

law = json.loads(Path(__file__).with_name('peer-roster-publication-close.json').read_text())
actions = {
    'commit': 'update roster set commits=commits+1 where commits=0 and cancelled=0 and reserved=1 and source=?',
    'cancel': 'update roster set cancelled=1 where reserved=1 and source=?',
    'release-blocker': 'update roster set blocker=0 where source=?',
    'close-child': 'update roster set child=0 where blocker=0 and source=?',
    'return-parent': 'update roster set parent_alias=0 where child=0 and source=?',
    'remove': 'update roster set reserved=0 where child=0 and parent_alias=0 and source=?',
}
with sqlite3.connect(':memory:') as db:
    db.execute('create table roster (source text, commits integer, cancelled integer, blocker integer, child integer, parent_alias integer, reserved integer)')
    count = 0
    for case in law['cases']:
        db.execute('delete from roster')
        db.execute('insert into roster values (?, 0, 0, 1, 1, 1, 1)', ('same',))
        for action, source, *expected in case['steps']:
            db.execute(actions[action], (source,))
            row = db.execute('select commits, child, parent_alias, reserved from roster').fetchone()
            assert row == tuple(expected), (case['name'], action, row)
            count += 1
    print(f'{len(law["cases"])} peer publication retirement traces passed, {count} exact transitions')
