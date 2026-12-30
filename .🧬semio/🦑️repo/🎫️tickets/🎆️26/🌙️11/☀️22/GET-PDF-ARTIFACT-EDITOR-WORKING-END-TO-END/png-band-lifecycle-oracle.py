import json,pathlib,sqlite3
p=pathlib.Path(__file__).parent
spec=json.loads((p/'png-band-lifecycle-cases.json').read_text())
expected=json.loads((p/'🗑️generated'/'png-band-js-trace.json').read_text())
db=sqlite3.connect(':memory:');db.row_factory=sqlite3.Row
db.execute('create table state(row integer, previous integer, filtered integer, accepted integer, pending integer, sink integer, complete integer, cancelled integer, closed integer)')
for case,ref in zip(spec['cases'],expected):
 db.execute('delete from state');db.execute('insert into state values(0,0,0,0,0,0,0,0,0)');actual=[]
 for op,n,grant in case['events']:
  result='blocked'
  def upd(sql,args=()):
   global result
   if db.execute(sql,args).rowcount: result='ok'
  if op=='cancel':upd('update state set cancelled=1 where cancelled=0 and closed=0')
  elif op=='publish':
   if db.execute('select 1 from state where cancelled=0 and complete=1 and closed=1 and pending=0 and row=0 and previous=0 and sink>0').fetchone():result='ok'
  elif op=='close' and grant:
   state=db.execute('select * from state').fetchone()
   if not state['closed'] and (state['cancelled'] or state['complete']):
    if state['cancelled'] and state['pending']:upd('update state set pending=0')
    elif state['row']:upd('update state set row=0, filtered=0, accepted=0')
    elif state['previous']:upd('update state set previous=0')
    else:upd('update state set closed=1')
  elif grant:
   where=' and cancelled=0 and closed=0'
   queries={'offer':('update state set row=?,accepted=0,filtered=0 where row=0 and ?>0 and complete=0'+where,(n,n)),'filter':('update state set filtered=1 where row>0 and filtered=0'+where,()),'accept':('update state set accepted=accepted+? where filtered=1 and ?>0 and accepted+?<=row'+where,(n,n,n)),'emit':('update state set pending=1 where complete=0 and pending=0 and ?=1'+where,(n,)),'drain':('update state set pending=0,sink=sink+1 where pending=1 and sink+1<=?'+where,(spec['sinkLimit'],)),'retire':('update state set previous=0 where previous>0 and ((row>0 and filtered=1) or complete=1)'+where,()),'finish':('update state set previous=row,row=0,filtered=0,accepted=0 where row>0 and filtered=1 and accepted=row and previous=0'+where,()),'complete':('update state set complete=1 where row=0 and pending=0'+where,())}
   if op in queries:upd(*queries[op])
  state=dict(db.execute('select * from state').fetchone());actual.append([result,state])
 assert actual==ref['trace'],(case['name'],actual,ref['trace'])
print('Independent SQLite custody transitions: %d scenarios passed'%len(spec['cases']))
