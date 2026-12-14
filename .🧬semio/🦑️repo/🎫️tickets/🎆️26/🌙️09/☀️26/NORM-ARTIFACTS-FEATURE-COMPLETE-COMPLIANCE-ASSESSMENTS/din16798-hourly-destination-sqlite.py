import json, sqlite3, sys

with open(sys.argv[1], encoding='utf-8') as file:
    law = json.load(file)
db = sqlite3.connect(':memory:')
query = '''select json_extract(value, '$.name'), json_extract(value, '$.accepted'),
    json_extract(value, '$.revisionByte') = ? and json_extract(value, '$.selected') = ?
    and json_extract(value, '$.path') = 'zones[id=' || ? || '].hourlyComfort'
    from json_each(?)'''
rows = db.execute(query, (law['revisionByte'], law['zone'], law['zone'], json.dumps(law['cases']))).fetchall()
assert all(bool(expected) == bool(actual) for _, expected, actual in rows), rows
print(f'{len(rows)} destination cases agree with SQLite JSON1')
