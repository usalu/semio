import json
import pathlib
import sqlite3

laws = json.loads(pathlib.Path(__file__).with_suffix('.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table state (envelope text, head text, catalog text, job text)')
for law in laws:
    db.execute('delete from state')
    db.execute("insert into state values ('hydration', 'archive', 'hydration', 'absent')")
    for action in law['steps']:
        if action == 'begin':
            db.execute("update state set job='constructing' where job='absent'")
        elif action == 'refuse':
            db.execute("update state set job='absent' where job='constructing'")
        elif action == 'accept':
            db.execute("update state set envelope='replacement', head='replacement', job='accepted' where job='constructing'")
        elif action == 'cancel':
            db.execute("update state set job=case job when 'accepted' then 'cancelling' else 'cancelled' end")
        elif action != 'deny':
            raise ValueError(action)
    actual = db.execute('select envelope, head, catalog, job from state').fetchone()
    expected = tuple(law[key] for key in ('envelope', 'head', 'catalog', 'job'))
    assert actual == expected, (law['name'], actual, expected)
print(f'{len(laws)} custody laws passed')
