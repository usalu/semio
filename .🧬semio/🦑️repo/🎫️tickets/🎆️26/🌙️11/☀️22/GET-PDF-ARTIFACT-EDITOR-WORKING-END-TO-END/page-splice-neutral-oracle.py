import json,pathlib,sqlite3
cases=json.loads(pathlib.Path(__file__).with_name('page-splice-neutral-vectors.json').read_text())
def inputs(case):return [[f'op{i:05}' for i in range(case['generated'])]] if 'generated' in case else case['pages']
def expected(case):
 if 'expected' in case:return case['expected']
 spec=case['expectedGenerated'];return [[*[f'op{i:05}' for i in range(spec['prefix'])],*spec['insert'],*[f'op{i:05}' for i in range(spec['suffixFrom'],case['generated'])]]]
def model(c,pages):
 if c['index']>=len(pages):return None
 held=pages[c['index']];end=0;out=[]
 for s in c['splices']:
  if s['at']<end or s['at']+s['remove']>len(held):return None
  out.extend(held[end:s['at']]);out.extend(s['insert']);end=s['at']+s['remove']
 out.extend(held[end:]);return [out if i==c['index'] else page[:] for i,page in enumerate(pages)]
def sql(c,pages):
 db=sqlite3.connect(':memory:');db.executescript('create table op(page integer,pos integer,value text);create table splice(seq integer,at integer,n integer);create table ins(seq integer,sub integer,value text);')
 db.executemany('insert into op values(?,?,?)',((i,j,x) for i,page in enumerate(pages) for j,x in enumerate(page)))
 for seq,s in enumerate(c['splices']):db.execute('insert into splice values(?,?,?)',(seq,s['at'],s['remove']));db.executemany('insert into ins values(?,?,?)',((seq,i,x) for i,x in enumerate(s['insert'])))
 if c['index']>=len(pages):return None
 valid=db.execute('select not exists(select 1 from splice s where s.at<0 or s.n<0 or s.at+s.n>? or exists(select 1 from splice p where p.seq=s.seq-1 and s.at<p.at+p.n))',(len(pages[c['index']]),)).fetchone()[0]
 if not valid:return None
 rows=db.execute('select page,value from (select page,pos as anchor,1 as ord,0 as sub,value from op o where page<>? or not exists(select 1 from splice s where o.pos>=s.at and o.pos<s.at+s.n) union all select ?,s.at,0,i.seq*100000+i.sub,i.value from ins i join splice s on s.seq=i.seq) order by page,anchor,ord,sub',(c['index'],c['index'])).fetchall();out=[[] for _ in pages]
 for page,val in rows:out[page].append(val)
 return out
for case in cases:
 pages=inputs(case);a=model(case,pages);b=sql(case,pages);assert a==b,(case['id'],'sql mismatch');assert (a is None) == case.get('invalid',False),case['id']
 if a is not None:assert a==expected(case),case['id']
print(f'{len(cases)} page-splice cases agree with independent SQLite ordering')
