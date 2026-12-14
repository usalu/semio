import io, json, math, pathlib, re, sqlite3, sys
here=pathlib.Path(__file__).parent
sys.path.insert(0,str(here/'🗑️generated'/'xlsx-oracle-deps'))
from openpyxl import Workbook, load_workbook
rows=json.loads((here/'xlsx-numeric-batch-proposed-cases-dec13.json').read_text())['cases']
number=re.compile(r'[+-]?(?:(?:[0-9]+(?:\.[0-9]*)?)|(?:\.[0-9]+))(?:[eE][+-]?[0-9]+)?\Z')
for case in rows:
 db=sqlite3.connect(':memory:')
 db.execute('create table cells (row integer, col integer, value text, kind text, style integer, primary key(row,col))')
 db.executemany('insert into cells values (?,?,?,?,?)',[(x['row'],x['column'],x['lexeme'],x['kind'],x['style']) for x in case['initial']]);db.commit()
 before=db.execute('select * from cells order by row,col').fetchall()
 def run(cancel_after=None):
  try:
   db.execute('begin')
   if not case['revisionMatches']:raise ValueError('stale')
   seen=set()
   for index,edit in enumerate(case['edits']):
    key=edit['row'],edit['column'];text=edit['lexeme']
    if key in seen or not (1<=key[0]<=1048576 and 0<=key[1]<16384) or not number.fullmatch(text) or not math.isfinite(float(text)):raise ValueError('invalid')
    seen.add(key)
    old=db.execute('select kind from cells where row=? and col=?',key).fetchone()
    if old!=('number',):raise ValueError('unsupported target')
    db.execute('update cells set value=? where row=? and col=?',(text,*key))
    if cancel_after==index:raise ValueError('cancelled')
   db.commit();return 'applied' if case['edits'] else 'noop'
  except ValueError:
   db.rollback();return 'refused'
 for i in range(len(case['edits'])):
  assert run(i)=='refused' and db.execute('select * from cells order by row,col').fetchall()==before, (case['name'],i)
 result=run();after=db.execute('select * from cells order by row,col').fetchall()
 assert result==case['expected'],(case['name'],result)
 if result=='refused':assert after==before,case['name']
 else:
  assert [(r,c,k,s) for r,c,v,k,s in after]==[(r,c,k,s) for r,c,v,k,s in before]
  wb=Workbook();sheet=wb.active
  for r,c,v,k,style in after:
   sheet.cell(r,c+1,float(v) if k=='number' else '='+v)
  data=io.BytesIO();wb.save(data);data.seek(0);actual=load_workbook(data,data_only=False).active
  for r,c,v,k,style in after:
   assert actual.cell(r,c+1).value==(float(v) if k=='number' else '='+v),case['name']
 db.close()
print(f'SQLite and openpyxl: {len(rows)} proposed cases passed')
