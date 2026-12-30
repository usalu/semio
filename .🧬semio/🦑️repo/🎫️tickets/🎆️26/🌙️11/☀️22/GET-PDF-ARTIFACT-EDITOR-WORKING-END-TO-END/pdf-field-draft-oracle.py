"""🧾 Independently evaluate field draft events with SQLite transitions."""
import json, sqlite3
from pathlib import Path
data=json.loads(Path(__file__).with_name('pdf-field-draft-cases.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table state(rev text, value text, draft text, phase text, op text, pending text, receipt text, cancelled integer, base_rev text, base_value text)')
def finish():
 db.execute("update state set op=null,pending=null,receipt=null,cancelled=0,phase=case when draft=value then 'clean' else 'dirty' end where op is not null and cancelled=0 and receipt=rev and pending=value")
def retire():
 db.execute("update state set phase=case when base_rev!=rev or base_value!=value then 'conflict' when draft=value then 'clean' else 'dirty' end,op=null,pending=null,receipt=null,cancelled=0")
for case in data['cases']:
 db.execute('delete from state');base=data['base']
 db.execute("insert into state values(?,?,?,'clean',null,null,null,0,null,null)",(base['revision'],base['value'],base['value']))
 for event in case['events']:
  kind,*args=event
  if kind=='change': db.execute("update state set draft=?,phase=case when op is not null then phase when value=? then 'clean' else 'dirty' end where phase!='conflict'",(args[0],args[0]))
  elif kind=='submit': db.execute("update state set phase='pending',op='op1',pending=draft,receipt=null,cancelled=0,base_rev=rev,base_value=value where phase='dirty' and op is null")
  elif kind=='receipt':
   op,status,rev,*target=args
   if (not target or target[0]==base['target']) and db.execute('select count(*) from state where op=?',(op,)).fetchone()[0]:
    if status=='failed': retire()
    elif status=='applied': db.execute('update state set receipt=? where op=?',(rev,op));finish()
  elif kind=='publish':
   rev,value,*scope=args
   if scope and (scope[0]!=base['owner'] or (len(scope)>1 and scope[1]!=base['target'])): continue
   row=db.execute('select rev,value,phase,op from state').fetchone()
   if row[3] is not None: db.execute('update state set rev=?,value=?',(rev,value));finish()
   elif row[0]!=rev or row[1]!=value:
    if row[2]=='clean': db.execute('update state set rev=?,value=?,draft=?',(rev,value,value))
    else: db.execute("update state set rev=?,value=?,phase='conflict'",(rev,value))
  elif kind=='cancel': db.execute('update state set cancelled=1 where op=?',(args[0],))
  elif kind=='terminal':
   if db.execute('select count(*) from state where op=? and cancelled=1',(args[0],)).fetchone()[0]: retire()
  elif kind=='discard': db.execute("update state set draft=value,phase='clean' where op is null")
 draft,phase=db.execute('select draft,phase from state').fetchone()
 assert {'draft':draft,'phase':phase}==case['expected'],case['name']
print(str(len(data['cases']))+' independent SQLite field-owner controls passed')
