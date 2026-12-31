"""🖱️ Independently checks the alternating drag fixture with SQLite."""
import json
import sqlite3
from pathlib import Path

vector = json.loads(Path(__file__).with_name('bim-drag-speed-vectors.json').read_text())
db = sqlite3.connect(':memory:')
rows = db.execute('''with recursive n(i) as (values(0) union all select i+1 from n where i<7)
  select case when i%2=0 then :start else :start+:distance end,
         case when i%2=0 then :start+:distance else :start end from n''',
  {'start': vector['start'], 'distance': vector['displacement']}).fetchall()
assert [row[0] for row in rows] == vector['starts']
assert [row[1] for row in rows] == vector['ends']
assert all(0 <= y <= 1 for row in rows for y in row)
preview = db.execute('''with recursive n(i) as (values(1) union all select i+1 from n where i<8)
  select :start+:distance*i/8 from n''', {'start': vector['start'], 'distance': vector['displacement']}).fetchall()
assert [row[0] for row in preview] == vector['preview']
assert rows[-1][1] == vector['start']
print('SQLite confirms eight bounded alternating commits and eight initial preview positions')
