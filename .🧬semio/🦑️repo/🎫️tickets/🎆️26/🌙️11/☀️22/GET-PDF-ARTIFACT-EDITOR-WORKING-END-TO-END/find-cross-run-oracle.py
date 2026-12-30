import json, sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name('find-cross-run-vectors.json').read_text())['cases']
for case in cases:
 db=sqlite3.connect(':memory:')
 db.execute('create table ops(seq integer primary key, kind text, id text, text text, eligible integer)')
 in_text=False
 for i,o in enumerate(case['ops']):
  if o['kind']=='BT': in_text=True
  elif o['kind'] in ('ET','page'): in_text=False
  rect=o.get('rect',[])
  eligible=in_text and o['kind']=='Tj' and o.get('visible') is True and o.get('displayed') is True and bool(o.get('text')) and len(rect)==4 and rect[2]>0 and rect[3]>0
  db.execute('insert into ops values(?,?,?,?,?)',(i,o['kind'],o.get('id'),o.get('text'),eligible))
 rows=db.execute('''with recursive spans(first,last,text,ids,n) as (
 select seq,seq,text,json_array(id),1 from ops where eligible
 union all
 select s.first,o.seq,s.text||o.text,json_insert(s.ids,'$[#]',o.id),s.n+1 from spans s join ops o on o.seq=s.last+1 and o.eligible where length(s.text||o.text)<=length(?)
 ) select ids from spans where n>=2 and text=? order by first,last''',(case['query'],case['query'])).fetchall()
 actual=[json.loads(row[0]) for row in rows]
 assert actual==case['hits'],(case['name'],actual)
 db.close()
print(f'{len(cases)} independent SQLite adjacency cases passed')
