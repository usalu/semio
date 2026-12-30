import json,pathlib,sqlite3
cases=json.loads(pathlib.Path(__file__).with_name('attachment-guarded-field-vectors.json').read_text())['cases']
def create(case):
 db=sqlite3.connect(':memory:');db.executescript('create table document(id text, instance text, generation integer, base text);create table file(id text primary key, version integer, description text, payload blob, filename text);create table journal(target text, expected integer, before text, after text);')
 db.execute('insert into document values(?,?,?,?)',(case.get('currentDoc',case['doc']),case.get('currentInstance',case['instance']),case['currentGen'],case.get('currentBase',format(case['currentGen'],'064x'))))
 if not case.get('missing'):db.execute('insert into file values(?,?,?,?,?)',(case['target'],case['currentGen'],case['current'],b'\x00\xff','same.bin'))
 db.commit();return db
def apply(db,event):
 before=db.execute('select version,description from file where id=?',(event['target'],)).fetchone()
 if before!=(event['version'],event['before']):return False
 if event['before']==event['after']:return True
 with db:
  result=db.execute('update file set description=?,version=version+1 where id=? and version=? and description is ?',(event['after'],event['target'],event['version'],event['before']))
  if result.rowcount!=1:return False
  db.execute('insert into journal values(?,?,?,?)',(event['target'],event['version'],event['before'],event['after']))
 return True
for c in cases:
 db=create(c);focus=(c['doc'],c['instance'],c['focusGen'],c.get('focusBase',format(c['focusGen'],'064x')));held=db.execute('select id,instance,generation,base from document').fetchone();item=db.execute('select version,description from file where id=?',(c['target'],)).fetchone();admitted=focus==held and item==(c['focusGen'],c['before'])
 event={'target':c['target'],'version':c['focusGen'],'before':c['before'],'after':c['after']}
 if c.get('race') is not None:
  db.execute('update file set version=version+1,description=? where id=?',(c['race'],c['target']));db.commit()
 if c.get('racePayload'):
  db.execute('update file set version=version+1,payload=? where id=?',(b'remote',c['target']));db.commit()
 baseline=list(db.execute('select * from file'));got=apply(db,event) if admitted else False
 assert got==c['accept'],c['id']
 if not got:assert list(db.execute('select * from file'))==baseline and db.execute('select count(*) from journal').fetchone()[0]==0,c['id']
 elif c.get('noop'):assert list(db.execute('select * from file'))==baseline and db.execute('select count(*) from journal').fetchone()[0]==0,c['id']
 else:
  assert db.execute('select payload,filename from file').fetchone()==(b'\x00\xff','same.bin')
  assert not apply(db,event),c['id']
  inverse={'target':event['target'],'version':event['version']+1,'before':event['after'],'after':event['before']}
  assert apply(db,inverse),c['id'];assert db.execute('select description from file').fetchone()[0]==event['before']
  redo={'target':event['target'],'version':event['version']+2,'before':event['before'],'after':event['after']}
  assert apply(db,redo),c['id'];assert db.execute('select description from file').fetchone()[0]==event['after']
  replay=create(c);assert apply(replay,event) and replay.execute('select description,payload,filename from file').fetchone()==(event['after'],b'\x00\xff','same.bin');replay.close()
 db.close()
c=cases[0];db=create(c);event={'target':'a','version':4,'before':'old','after':'new'};assert apply(db,event);db.execute('update file set version=version+1,description=? where id=?',('remote','a'));db.commit();held=list(db.execute('select * from file'));count=db.execute('select count(*) from journal').fetchone()[0];assert not apply(db,{'target':'a','version':5,'before':'new','after':'old'});assert list(db.execute('select * from file'))==held and db.execute('select count(*) from journal').fetchone()[0]==count;db.close()
print(f'{len(cases)} independent SQLite focus, race, replay, inverse and redo cases plus stale undo passed')
