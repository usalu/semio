import copy, json, random, sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name('replace-linear-plan-vectors.json').read_text())['cases']
barriers={'ET','BT','Tm','T*','Td','quote','double'}
shows={'Tj','TJ'}
def following(ops,index):
 db=sqlite3.connect(':memory:');db.execute('create table op(i integer primary key,k text)');db.executemany('insert into op values(?,?)',[(i,x['k']) for i,x in enumerate(ops)])
 row=db.execute("select k from op where i>? and k in ('ET','BT','Tm','T*','Td','quote','double','Tj','TJ') order by i limit 1",(index,)).fetchone();db.close()
 return 'end' if row is None else 'show' if row[0] in shows else 'barrier'
def rewrite(op,e,following_kind):
 if e.get('failFont') or op['k'] not in ('Tj','TJ','quote','double'):return None
 restore=[]
 if following_kind=='show':
  if e.get('singular') or (e['advance']!=0 and e['size']*e['scale']==0):return None
  restore.append({'k':'Tm','line':e['line']})
  if e['advance']!=0:restore.append({'k':'TJ','amount':-e['advance']*100000/(e['size']*e['scale'])})
 paint={'k':'Tj','text':e['text']} if op['k']=='TJ' and e.get('directional') else {**op,'text':e['text']}
 if e['font']==e['oldFont']:return [paint]+restore
 out=[]
 if paint['k']=='quote':out.append({'k':'T*'});paint={'k':'Tj','text':e['text']}
 elif paint['k']=='double':out.extend([{'k':'Tw','value':paint['word']},{'k':'Tc','value':paint['char']},{'k':'T*'}]);paint={'k':'Tj','text':e['text']}
 out.extend([{'k':'Tf','name':e['font'],'size':e['size']},paint])
 if e['oldFont']:out.append({'k':'Tf','name':e['oldFont'],'size':e['size']})
 return out+restore
def run(ops,edits,planned):
 result=copy.deepcopy(ops);staged={};resources=[];refused=0
 for e in sorted(edits,key=lambda x:x['at'],reverse=True):
  original=ops if planned else result
  replacement=rewrite(original[e['at']],e,following(original,e['at']))
  if replacement is None:refused+=1;continue
  if e.get('fontMutation'):resources.append(e['fontMutation'])
  if planned:staged[e['at']]=replacement
  else:result[e['at']:e['at']+1]=replacement
 if planned:result=[piece for i,op in enumerate(ops) for piece in staged.get(i,[op])]
 return result,resources,refused
for c in cases:
 old=run(c['ops'],c['edits'],False);new=run(c['ops'],c['edits'],True)
 assert old==new,(c['name'],old,new)
 assert [o['k'] for o in old[0]]==c['kinds'],c['name']
 assert old[1:]==(c['resources'],c['refused']),c['name']
r=random.Random(2507)
kinds=['Tj','TJ','quote','double','Td','TD','Tm','T*','color','Tf','Tc','ET','BT']
for turn in range(600):
 ops=[];edits=[]
 for index in range(r.randrange(2,20)):
  kind=r.choice(kinds);o={'k':kind}
  if kind in ('Tj','TJ','quote','double'):o['text']='old'
  if kind=='double':o.update(word=2,char=3)
  ops.append(o)
  if kind in ('Tj','TJ','quote','double') and r.randrange(2)==0:
   edits.append(dict(at=index,text='new',oldFont='F0',font=r.choice(['F0','F1']),size=10,scale=r.choice([0,100]),advance=r.choice([0,12]),line='L'+str(index),directional=bool(r.randrange(2)),singular=r.randrange(8)==0,failFont=r.randrange(9)==0,fontMutation='M'+str(index)))
 assert run(ops,edits,False)==run(ops,edits,True),turn
print(f'{len(cases)} independent SQLite/Python cases and 600 seeded differential programs passed')
