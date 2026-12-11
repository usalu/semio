import json
import pathlib
import sqlite3

repo = pathlib.Path(__file__).resolve().parents[8]
fixture = repo / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧪️tests/🔁️reinstall/🔣️.json'
if not fixture.exists():
    repo = pathlib.Path.cwd()
    fixture = repo / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧪️tests/🔁️reinstall/🔣️.json'
cases = json.loads(fixture.read_text())['sourceRootCases']
db = sqlite3.connect(':memory:')
db.execute('create table paired(path text primary key)')
db.executemany('insert into paired values (?)', [('first',), ('second',)])
query = '''with recursive parents(path, depth) as (
    values (?, 0)
    union all
    select substr(path, 1, length(path) - instr(reverse(path), '/')), depth + 1
    from parents
    where instr(reverse(path), '/') > 0 and depth < 31
) select path from parents join paired using(path) order by depth limit 1'''
db.create_function('reverse', 1, lambda value: value[::-1])
for case in cases:
    found = db.execute(query, (case['start'],)).fetchone()
    assert (found[0] if found else None) == case['root'], case['name']
print(f"SQLite paired-root oracle: {len(cases)} cases passed")
