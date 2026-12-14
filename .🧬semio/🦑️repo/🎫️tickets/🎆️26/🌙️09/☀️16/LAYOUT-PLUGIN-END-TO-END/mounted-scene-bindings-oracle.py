import json, sqlite3, pathlib
path = pathlib.Path(__file__).with_name('mounted-scene-bindings-vectors.json')
cases = json.loads(path.read_text())
db = sqlite3.connect(':memory:')
for case in cases:
    rows = db.execute('''select cast(n.key as integer), (select cast(a.key as integer) from json_each(?) a where a.value = json_extract(n.value, '$.asset') order by cast(a.key as integer) limit 1) from json_each(?) n where json_extract(n.value, '$.kind') != 'group' order by cast(n.key as integer)''', (json.dumps(case['assets']), json.dumps(case['nodes']))).fetchall()
    assert [list(row) for row in rows] == case['rows']
