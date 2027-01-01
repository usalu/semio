#!/usr/bin/env python3
"""🧪️ The smaller sync program beside the program of the Macs, in scratch stores only.

TRIAL=program-trial.py zsh base-trial.sh <new program> <new scratch folder> --old=<fb1d489b program> [--watch=<seconds nobody-takes is watched, 1200>] [--control=<seconds the control may take, 2400>]
Three worlds: `main` (a stays old; b is old, then new, then old, then new), `silent` (a machine whose program finds its seal later) and `spread` (two old programs installed as on a Mac, the new one sealed beside them).
"""
import os,sys,time,json
exec(open(os.path.dirname(os.path.abspath(__file__))+'/trial-common.py',encoding='utf8').read())
rows=[]
def row(number,what,found,good):rows.append((number,what,found,'passed' if good else 'FAILED'));print(f'row {number}: {what}: {found}: {rows[-1][3]}',flush=True)
def guarded(number,part):
 try:part()
 except Exception as error:row(number,'the part stopped',f'{type(error).__name__}: {error}',False)
def need(condition,limit,what):
 if not until(condition,limit):raise RuntimeError(f'not reached within {limit} s: {what}')

class World:
 def __init__(self,name,first,second):
  self.root=f'{S}/{name}';self.store=f'{self.root}/store';self.name=name;self.trees=(first,second)
  os.makedirs(self.root)
  for tree in self.trees:scratch_tree(self.tree(tree))
  replica('old','seed','--group','g1','--origin',self.origin(first),'--store',self.store,'--worktree',self.tree(first))
  replica('old','join','--group','g1','--origin',self.origin(second),'--store',self.store,'--worktree',self.tree(second))
 def tree(self,t):return f'{self.root}/{t}'
 def origin(self,t):return f'scratch-{self.name}-{t}'
 def put(self,t,path,text):
  os.makedirs(os.path.dirname(f'{self.tree(t)}/{path}'),exist_ok=True);open(f'{self.tree(t)}/{path}','w').write(text)
 def text(self,t,path):return read(f'{self.tree(t)}/{path}')
 def sent(self,t,path,text=None):return [e for e in events(self.store,self.origin(t),path) if text is None or e.get('sha256')==sha(text)]
 def start(self,t,label,**more):start(f'{self.name}-{t}',PROGRAM[label],self.tree(t),self.store,f'{self.root}/{t}.log',**more)
 def stop(self,t):stop(f'{self.name}-{t}')
 def lists(self,t):return [read(f'{self.tree(t)}/.cache/f/boot/first-start.json'),read(f'{self.store}/v1/origins/{self.origin(t)}/first-start.json')]
 def body(self,t):
  text=self.lists(t)[0]
  return json.loads(json.loads(text)['body']) if text else {'takes':0,'rows':[]}
 def listed(self,t):return sorted(item[0] for item in self.body(t)['rows'])
 def finding(self,t,kind):
  try:faults=json.load(open(f'{self.store}/v1/origins/{self.origin(t)}/attest.json')).get('faults') or []
  except (OSError,ValueError):return None
  found=next((json.dumps(f,ensure_ascii=False) for f in faults if f.get('kind')==kind),None)
  if found:return found
  try:return next((json.dumps(f,ensure_ascii=False) for f in json.load(open(f'{self.tree(t)}/.cache/f/health.json')).get('findings') or [] if f.get('kind')==kind),None)
  except (OSError,ValueError):return None

def stand_in(name,seconds):
 path=f'{S}/{name}';free=f'{S}/git-free'
 open(path,'w').write(f'#!/bin/sh\ncase " $* " in *..*) ;; *" --name-only "*) n=0; while [ $n -lt {seconds} ] && [ ! -e "{free}" ]; do sleep 1; n=$((n+1)); done ;; esac\nexec /usr/bin/git "$@"\n');os.chmod(path,0o755)
 return path
SLOW,NEVER=stand_in('git-40s',40),stand_in('git-never',3600)

def framework(world,t,ours):
 world.put(t,'🧰️framework/marker.rs',f'// ours: {ours}\n')
def native_digest(tree):
 data=open(f'{tree}/🧰️framework/marker.rs','rb').read()
 return hashlib.sha256(f'🧰️framework/marker.rs\0{len(data)}\0'.encode()+data).hexdigest()

def spread_setup():
 world=World('spread','e','f')
 for t in ('e','f'):framework(world,t,'no')
 world.live=native_digest(world.tree('e'));framework(world,'e','yes');world.ours=native_digest(world.tree('e'));framework(world,'e','no')
 seal(world.store,'old');seal(world.store,'new',world.ours)
 for t in ('e','f'):
  entry=f'{world.root}/entry-{t}';os.makedirs(f'{entry}/native');shutil.copy(PROGRAM['old'],f'{entry}/native/repo');os.chmod(f'{entry}/native/repo',0o755)
  open(f'{entry}/native/repo.digest','w').write(world.live)
  start(f'spread-{t}',f'{entry}/native/repo',world.tree(t),world.store,f'{world.root}/{t}.log',home=f'{world.root}/home-{t}',SEMIO_FLEET_ENTRY_DIR=entry)
 world.begun=time.time();return world
def installed(world,t):
 entry=f'{world.root}/entry-{t}/native'
 return digest_of(f'{entry}/repo'),(read(f'{entry}/repo.digest') or '').strip()
def spread_judge(world):
 time.sleep(max(0,int(option('watch','1200'))-(time.time()-world.begun)))
 state={t:(installed(world,t)[0]==TODAY,installed(world,t)[1]==world.live,daemons[f'spread-{t}'].poll() is None) for t in 'ef'}
 row('8','two old programs, the new one sealed beside them, our source in neither folder',f'watched {int(time.time()-world.begun)} s; (old file, old digest, running) {state}',all(all(v) for v in state.values()))
 framework(world,'e','yes')
 took=until(lambda:installed(world,'e')[0]==digest_of(PROGRAM['new']),int(option('control','2400')))
 row('9','control: our source put into one folder, that one takes the program, the other not',f"e {'took it' if took else 'did not take it'}, f {'old' if installed(world,'f')[0]==TODAY else 'CHANGED'}",took and installed(world,'f')[0]==TODAY)

def main_rows():
 w=World('main','a','b');seal(w.store,'old');seal(w.store,'new')
 w.start('a','old');w.start('b','old');time.sleep(5)
 for path in ('known.txt','plain-a.txt','plain-b.txt'):w.put('a',path,f'{path} one\n')
 need(lambda:all(w.text('b',p)==f'{p} one\n' for p in ('known.txt','plain-a.txt','plain-b.txt')),300,'the base files reach b')
 time.sleep(10);w.stop('b');w.stop('a')
 w.put('b','known.txt','known.txt changed and unsent\n');w.put('b','new-unsent.txt','new and unsent\n');time.sleep(3)
 w.start('a','old',SEMIO_GIT=SLOW);w.start('b','new',SEMIO_GIT=SLOW);time.sleep(180)
 held=not w.sent('b','new-unsent.txt') and not w.sent('b','known.txt','known.txt changed and unsent\n') and w.text('a','known.txt')=='known.txt one\n' and w.text('b','known.txt')=='known.txt changed and unsent\n'
 finding=w.finding('b','old-unsent')
 row('3','old unsent work stays, a new and a changed file',f"{'held' if held else 'LEFT'}, status: {finding}",held and finding is not None and '2 + 0' in finding)
 before=w.lists('b');once=before[0]==before[1] and w.body('b')['takes']==1 and w.listed('b')==['known.txt','new-unsent.txt']
 w.stop('b');w.start('b','new',SEMIO_GIT=SLOW);time.sleep(90)
 row('4','the list is written once, two equal copies',f"takes {w.body('b')['takes']}, rows {w.listed('b')}, {'unchanged by a restart' if w.lists('b')==before else 'CHANGED by a restart'}",once and w.lists('b')==before)
 w.put('b','fresh.txt','present work of b\n');w.put('a','fresh-old.txt','present work of a\n')
 left=until(lambda:w.text('a','fresh.txt')=='present work of b\n',240);time.sleep(60)
 row('1','a new file leaves although git takes 40 s',f"new program {'sent' if left else 'held'}; old program beside it {'sent' if w.sent('a','fresh-old.txt') else 'held'}",left and not w.sent('a','fresh-old.txt'))
 w.put('b','plain-b.txt','edited by b\n');w.put('a','plain-a.txt','edited by a\n')
 there=until(lambda:w.text('a','plain-b.txt')=='edited by b\n',180);back=until(lambda:w.text('b','plain-a.txt')=='edited by a\n',180)
 row('2','an edit reaches the other side, both directions',f"new to old {'arrived' if there else 'NOT'}, old to new {'arrived' if back else 'NOT'}",there and back)
 w.stop('a');w.start('a','old')
 key=lambda who:f'-----BEGIN OPENSSH PRIVATE KEY-----\nbm90IGEga2V5LCBhIHRyaWFsIG9m{who}\n-----END OPENSSH PRIVATE KEY-----\n'
 w.put('a','notes-of-a.txt',key('YQ'));w.put('b','notes-of-b.txt',key('Yg'));w.put('b','beside.txt','beside the key\n')
 control=until(lambda:w.sent('a','notes-of-a.txt'),180);beside=until(lambda:w.sent('b','beside.txt'),180);time.sleep(60)
 blob=os.path.exists(f"{w.store}/v1/blobs/{sha(key('Yg'))[:2]}/{sha(key('Yg'))}")
 row('6','a private key is held',f"new program: {'SENT' if w.sent('b','notes-of-b.txt') else 'not sent'}, {'blob STORED' if blob else 'no blob'}, a file beside it {'sent' if beside else 'held'}; old program sends its own: {'yes' if control else 'no'}",control and beside and not w.sent('b','notes-of-b.txt') and not blob)
 w.stop('b');w.start('b','old',SEMIO_GIT=NEVER);time.sleep(20);w.put('b','old-again.txt','made while the old program is back\n');time.sleep(150)
 by_old={p:bool(w.sent('b',p,t)) for p,t in (('known.txt','known.txt changed and unsent\n'),('new-unsent.txt','new and unsent\n'),('old-again.txt','made while the old program is back\n'))}
 rows.append(('5a','what the old program sends when it is back (hazard, not judged)',str(by_old),'noted'));print(rows[-1])
 ran=daemons['main-b'].poll() is None;w.stop('b');w.start('b','new');time.sleep(180)
 still=[p for p,t in (('new-unsent.txt','new and unsent\n'),('old-again.txt','made while the old program is back\n')) if not by_old[p] and w.sent('b',p,t)]
 wanted={p for p in ('new-unsent.txt','old-again.txt') if not by_old[p]}
 row('5','forward again: what lies unsent is added, nothing held leaves',f"takes {w.body('b')['takes']}, rows {w.listed('b')}, left after the change back: {still}{'' if ran else ', THE OLD PROGRAM DID NOT RUN'}",ran and w.body('b')['takes']==2 and wanted<=set(w.listed('b')) and not still)
 w.stop('a');w.stop('b')

def silent_rows():
 w=World('silent','c','d');seal(w.store,'old')
 w.start('c','old');w.start('d','old');time.sleep(5);w.put('c','known.txt','one\n');need(lambda:w.text('d','known.txt')=='one\n',300,'known.txt reaches d');time.sleep(10);w.stop('d')
 w.put('d','known.txt','changed and unsent\n');w.put('d','new-unsent.txt','new and unsent\n');time.sleep(3)
 w.start('d','new');time.sleep(120)
 none=not w.sent('d','known.txt','changed and unsent\n') and not w.sent('d','new-unsent.txt')
 w.put('d','while-silent.txt','made while silent\n');time.sleep(30);silent=none and not w.sent('d','while-silent.txt')
 seal(w.store,'new');w.put('d','after.txt','made after the seal\n')
 sent=until(lambda:w.sent('d','after.txt'),300);time.sleep(90)
 old_stays=not w.sent('d','known.txt','changed and unsent\n') and not w.sent('d','new-unsent.txt')
 row('7','a machine that finds its seal by itself sends nothing old',f"silent before: {silent}; after the seal: new work {'sent' if sent else 'held'}, old work {'held' if old_stays else 'SENT'}",silent and sent and old_stays)
 w.stop('c');w.stop('d')

world=None
try:
 try:world=spread_setup()
 except Exception as error:row('8','the part stopped',f'{type(error).__name__}: {error}',False)
 guarded('1-6',main_rows)
 guarded('7',silent_rows)
 if world is not None:guarded('8-9',lambda:spread_judge(world))
finally:
 open(f'{S}/git-free','w').close();end_all()
for item in sorted(rows):print(' | '.join(item))
json.dump(rows,open(f'{S}/result.json','w'),ensure_ascii=False,indent=1)
judged=[r for r in rows if r[3]!='noted'];print(f"{sum(r[3]=='passed' for r in judged)} of {len(judged)} rows passed")
sys.exit(0 if len(judged)==9 and all(r[3]=='passed' for r in judged) else 1)
