#!/usr/bin/env python3
import json, sqlite3
from pathlib import Path
root=Path(__file__).parent
fixture=json.loads((root/'visible-tree-range-fixture.json').read_text())
module=(root/'visible-range-streaming.DRAFT.rs').resolve()
out=root/'🗑️generated'/'range-stream-fixture';out.mkdir(parents=True,exist_ok=True)
db=sqlite3.connect(':memory:')
db.executescript('CREATE TABLE nodes(path TEXT,parent TEXT,ord INTEGER,target TEXT,default_open INTEGER);CREATE TABLE opened(path TEXT,open INTEGER);')
for row in fixture['rows']:db.execute('INSERT INTO nodes VALUES (?,?,?,?,?)',(row['path'],row['parent'],row['order'],row['target'],int(row.get('defaultOpen',False))))
sql='''WITH RECURSIVE visible(path,target,k,opened) AS (
 SELECT n.path,n.target,printf('%08d',n.ord),coalesce(o.open,n.default_open) FROM nodes n LEFT JOIN opened o ON n.path=o.path WHERE n.parent IS NULL
 UNION ALL
 SELECT n.path,n.target,v.k||'/'||printf('%08d',n.ord),coalesce(o.open,n.default_open) FROM nodes n JOIN visible v ON n.parent=v.path LEFT JOIN opened o ON n.path=o.path WHERE v.opened=1
) SELECT path,target FROM visible WHERE target IS NOT NULL ORDER BY k'''
q=lambda value:json.dumps(value,ensure_ascii=False)
lines=[f'#[path = {q(str(module))}] mod stream;', 'use stream::{StreamRange,Row,Version,Offer};', 'const V:Version=Version{source:1,expansion:1};']
for i,case in enumerate(fixture['cases']):
 db.execute('DELETE FROM opened');db.executemany('INSERT INTO opened VALUES (?,?)',[(path,int(value)) for path,value in case['open'].items()]);rows=db.execute(sql).fetchall()
 for j,step in enumerate(case['steps']):
  lines += [f'#[test] fn fixture_{i}_{j}() {{', 'let mut job:StreamRange<str>=StreamRange::new(V,100);']
  if step.get('expectedRefusal'):
   lines += ['assert_eq!(job.offer(Row{target:"x",anchor:true,endpoint:false},1,100,Version{source:2,expansion:1},false),Offer::Stale);','assert!(matches!(job.finish(V,false),Err(Offer::Stale)));','}'];continue
  lines += ['let rows=[']
  for path,target in rows:lines.append(f'({q(target)},{str(path==case["anchor"]).lower()},{str(path==step["target"]).lower()}),')
  lines += ['];']
  lines.append('let mut grant=0; for (id,anchor,endpoint) in rows { let done=loop {grant+=1;match job.offer(Row{target:id,anchor,endpoint},1,grant,V,false) {Offer::Blocked=>{}, Offer::Consumed=>break false, Offer::Ready=>break true, other=>panic!("{other:?}")} }; if done {break;} }')
  expected=','.join(q(value) for value in step['expectedSelected']);lines += [f'assert_eq!(job.finish(V,false).unwrap(),vec![{expected}]);','}']
(out/'test.rs').write_text('\n'.join(lines)+'\n');print(out/'test.rs')
