import json
import pathlib
import sqlite3

fixture = json.loads(pathlib.Path(__file__).with_name('native-factory-routes.json').read_text(encoding='utf-8'))
connection = sqlite3.connect(':memory:')
connection.execute('create table routes (rank integer, tool text, owner text)')
for case in fixture['cases']:
    connection.execute('delete from routes')
    connection.executemany('insert into routes values (0, ?, ?)', ((tool, 'snapshot') for tool in case['snapshot']))
    connection.executemany('insert into routes values (1, ?, ?)', ((tool, 'bounded') for tool in case['bounded']))
    for rank, factory in enumerate(case['factories'], 2):
        connection.executemany('insert into routes values (?, ?, ?)', ((rank, tool, factory['id']) for tool in factory['tools']))
    row = connection.execute('select owner from routes where tool = ? order by rank limit 1', (case['tool'],)).fetchone()
    actual = row[0] if row else None
    assert actual == case['expected'], (case['id'], actual, case['expected'])
print(f"{len(fixture['cases'])} route cases passed with SQLite")
