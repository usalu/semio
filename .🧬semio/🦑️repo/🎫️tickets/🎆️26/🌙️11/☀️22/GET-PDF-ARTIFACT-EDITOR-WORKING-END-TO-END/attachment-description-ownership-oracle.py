import json,pathlib,sqlite3
cases=json.loads(pathlib.Path(__file__).with_name('attachment-description-ownership-vectors.json').read_text())['cases']
for c in cases:
 db=sqlite3.connect(':memory:');db.executescript('create table files(id text primary key, gen integer not null, description text, payload blob not null);create table journal(id text, before text, after text);')
 def put(v):
  db.execute('delete from files')
  if v is not None:db.execute('insert into files values(?,?,?,?)',(v['id'],v['gen'],v['prior'],b'\x00\xff'))
 put(c['current']);cap=c['captured'];row=db.execute('select id,gen,description from files where id=?',(cap['id'],)).fetchone();admitted=cap['gen'] is not None and row==(cap['id'],cap['gen'],cap['prior'])
 if 'beforeApply' in c:put(c['beforeApply'])
 before=list(db.execute('select * from files'))
 applied=False
 if admitted:
  with db:
   cur=db.execute('update files set description=? where id=? and gen=? and description is ?',(c['value'] or None,cap['id'],cap['gen'],cap['prior']))
   applied=cur.rowcount==1
   if applied and not c.get('noop'):db.execute('insert into journal values(?,?,?)',(cap['id'],cap['prior'],c['value']))
 assert applied==c['accept'],c['id']
 if not applied:assert list(db.execute('select * from files'))==before and db.execute('select count(*) from journal').fetchone()[0]==0,c['id']
 else:assert db.execute('select payload from files').fetchone()[0]==b'\x00\xff',c['id']
 db.close()
old={'id':'a','gen':1,'prior':'old'};new={'id':'b','gen':2,'prior':'other'}
db=sqlite3.connect(':memory:');db.execute('create table files(id text primary key,gen integer,description text)');db.execute('insert into files values(?,?,?)',(new['id'],new['gen'],new['prior']))
stale_draft='typed for a'
naive=db.execute('update files set description=? where id=? and gen=? and description is ?',(stale_draft,new['id'],new['gen'],new['prior']));assert naive.rowcount==1 and db.execute('select description from files where id=?',('b',)).fetchone()[0]==stale_draft
db.execute('update files set description=? where id=?',(new['prior'],new['id']))
guarded=db.execute('update files set description=? where id=? and gen=? and description is ?',(stale_draft,old['id'],old['gen'],old['prior']));assert guarded.rowcount==0 and db.execute('select description from files where id=?',('b',)).fetchone()[0]==new['prior'];db.close()
print(f'{len(cases)} independent SQLite admission/replay cases and refreshed-binding negative passed')
