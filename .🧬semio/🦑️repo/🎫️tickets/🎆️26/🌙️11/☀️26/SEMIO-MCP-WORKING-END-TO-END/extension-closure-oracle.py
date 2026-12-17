import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🔍️resolution/🧪️tests/closure-cases.json'
registry = root / '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json'
for case in json.loads(fixture.read_text()):
    db = sqlite3.connect(':memory:')
    db.execute('create table modules(id text, host text)')
    db.execute('create table deps(owner text, dep text, position integer)')
    for module in case['modules']:
        db.execute('insert into modules values (?, ?)', (module['pluginId'], module['extendsPluginId']))
        db.executemany('insert into deps values (?, ?, ?)', [(module['pluginId'], dep, i) for i, dep in enumerate(module['dependencies'])])
    duplicate = db.execute('select 1 from modules group by id having count(*) > 1').fetchone()
    order, visited, visiting = [], set(), set()
    def visit(identifier):
        if identifier in visited:
            return True
        if identifier in visiting or not db.execute('select 1 from modules where id = ?', (identifier,)).fetchone():
            return False
        visiting.add(identifier)
        for (dep,) in db.execute('select dep from deps where owner = ? order by position', (identifier,)):
            if not visit(dep):
                return False
        visiting.remove(identifier)
        visited.add(identifier)
        order.append(identifier)
        return True
    valid = not duplicate and visit(case['root'])
    while valid:
        candidates = [row[0] for row in db.execute('select id, host from modules') if row[1] in visited and row[0] not in visited]
        if not candidates:
            break
        for candidate in candidates:
            if candidate not in visited and not visit(candidate):
                valid = False
                break
    assert (order if valid else None) == case['expected'], case['id']
rows = json.loads(registry.read_text())['plugins']
db = sqlite3.connect(':memory:')
db.execute('create table catalog(id text, role text, host text)')
db.executemany('insert into catalog values (?, ?, ?)', [(r['pluginId'], r['role'], r.get('extends')) for r in rows])
assert db.execute('select role, host from catalog where id = ?', ('flow-extension-brep',)).fetchall() == [('extension', 'flow')]
print('SQLite: six closure cases and committed Flow/BREP declaration passed')
