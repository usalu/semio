from pathlib import Path
import json
import sqlite3

cases=json.loads(Path(__file__).with_name('bim-preview-retirement.vectors.json').read_text())
for case in cases:
 db=sqlite3.connect(':memory:')
 db.execute('pragma foreign_keys=on')
 db.execute('create table loan(id integer primary key)')
 db.execute('create table preview(id integer primary key, loan_id integer references loan(id) on delete restrict)')
 db.execute('insert into loan values(1)')
 db.execute('insert into preview values(1,1)')
 try:
  db.execute('delete from loan where id=1')
  raise AssertionError('dependent preview allowed its loan to retire')
 except sqlite3.IntegrityError:
  pass
 if not case['grant']:
  outcome='waiting'
 elif case['path'] in ('retiring-lane','close-lane'):
  outcome='blocked'
 else:
  db.execute('delete from preview where id=1')
  db.execute('delete from loan where id=1')
  outcome='closed'
 assert outcome == case['expected'],case['name']
 if outcome != 'closed':
  assert db.execute('select count(*) from loan').fetchone()[0] == 1
 db.close()
print(f'checked {len(cases)} preview retirement ordering cases against SQLite foreign keys')
