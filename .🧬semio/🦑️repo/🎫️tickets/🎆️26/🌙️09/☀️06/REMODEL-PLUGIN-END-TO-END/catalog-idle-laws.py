import json
import pathlib
import sqlite3

rows = json.loads(pathlib.Path(__file__).with_suffix('.json').read_text())
db = sqlite3.connect(':memory:')
query = '''select
case when :result='none' or (:performed=0 and :retained=0) then 0 else max(:performed,1) end,
case when :result='progress' and :retained>0 then 1 else 0 end,
case when :result='none' or (:performed=0 and :retained=0) then 1 else 0 end,
case when :result='progress' and (:performed>0 or :retained>0) then 1 else 0 end'''
for row in rows:
    actual = db.execute(query, row).fetchone()
    expected = (row['fuel'], row['mark'], int(row['awaitNewTurn']), int(row['observeIdle']))
    assert actual == expected, (row['name'], actual, expected)
print(f'{len(rows)} catalog idle reference laws passed')
