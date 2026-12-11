import json, sqlite3, sys
case = json.load(open(sys.argv[1]))['indexedJoin']
db = sqlite3.connect(':memory:')
db.executescript('CREATE TABLE stock (position INTEGER, id TEXT, name TEXT); CREATE TABLE curated (position INTEGER, id TEXT, count INTEGER);')
db.executemany('INSERT INTO stock VALUES (?, ?, ?)', ((i, x['id'], x['name']) for i, x in enumerate(case['stock'])))
db.executemany('INSERT INTO curated VALUES (?, ?, ?)', ((i, x['objectId'], x['count']) for i, x in enumerate(case['curated'])))
rows = db.execute('SELECT s.id, s.name, c.count FROM curated c JOIN stock s ON s.position = (SELECT MIN(position) FROM stock WHERE id = c.id) ORDER BY c.position').fetchall()
expected = case['expected']
assert [{'id': i, 'name': n, 'label': n, 'meshUrl': None, 'vortices': []} for i,n,_ in rows] == expected['objectKinds']
assert [{'id': i, 'count': c} for i,_,c in rows] == expected['curated']
print('SQLite join oracle passed:', rows)
