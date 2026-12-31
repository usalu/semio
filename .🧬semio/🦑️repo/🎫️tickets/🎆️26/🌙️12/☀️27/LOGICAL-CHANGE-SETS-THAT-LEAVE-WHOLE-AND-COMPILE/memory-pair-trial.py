#!/usr/bin/env python3
"""🐘️ Resident memory of the program of the Macs and of the smaller one, one after the other on the same copy of the real journals.

TRIAL=memory-pair-trial.py zsh base-trial.sh <new program> <new scratch folder> --old=<fb1d489b program> [--journals=/Users/Shared/semio-store/v1/origins] [--paths=2000] [--idle=600]
Each program first receives only (no seal in its scratch store), then finds its seal and 50 new files, which makes it ask the journals about them, then idles. It stops when less than 25 GiB stay free.
"""
import os,sys,time
exec(open(os.path.dirname(os.path.abspath(__file__))+'/trial-common.py',encoding='utf8').read())
exec(open(f'{TICKET}/resident.py',encoding='utf8').read())
journals,count,idle=option('journals','/Users/Shared/semio-store/v1/origins'),int(option('paths','2000')),int(option('idle','600'))
size=sum(os.path.getsize(os.path.join(r,f)) for r,_,fs in os.walk(journals) for f in fs)/2**30
print(f'journals {size:.2f} GiB, {free():.0f} GiB free, {count} scratch files per program')
if free()-3*size-1<28:sys.exit('fewer than 28 GiB would stay free')
shutil.copytree(journals,f'{S}/journals')
result={}
def measure(label):
 root=f'{S}/{label}';store,tree=f'{root}/store',f'{root}/tree';os.makedirs(f'{store}/v1')
 subprocess.run(['/bin/cp','-Rc',f'{S}/journals',f'{store}/v1/origins'],check=True)
 scratch_tree(tree)
 for index in range(count):
  folder=f'{tree}/d{index//1000:04}';os.makedirs(folder,exist_ok=True);open(f'{folder}/f{index%1000:03}.txt','w').write(f'{index}\n')
 replica(label,'join','--group','g1','--origin','scratch-memory','--store',store,'--worktree',tree)
 log=f'{root}/daemon.log';daemon=start(label,PROGRAM[label],tree,store,log)
 marks,begun,peak={},time.time(),0
 def sample(seconds,done=lambda:False):
  nonlocal peak
  until_=time.time()+seconds;high=now=0
  while time.time()<until_ and daemon.poll() is None and not done():
   now=resident(daemon.pid);high=max(high,now);peak=max(peak,now)
   if free()<25:raise RuntimeError(f'{free():.0f} GiB free, stopped')
   time.sleep(2)
  return high,now
 try:
  sample(3600,lambda:'"daemon.walk"' in (read(log) or ''))
  marks['receive only, to the first walk: peak']=peak;marks['receive only, 120 s later']=sample(120)[1];marks['seconds to the first walk']=int(time.time()-begun-120)
  seal(store,label)
  for index in range(50):open(f'{tree}/later-{index:02}.txt','w').write(f'later {index}\n')
  marks['sealed with 50 new files: peak']=sample(420)[0];marks['new files sent']=sum(bool(events(store,'scratch-memory',f'later-{index:02}.txt')) for index in range(50))
  marks[f'after {idle//60} idle minutes']=sample(idle)[1]
 finally:
  marks['peak']=peak;marks['exit before the end']=daemon.poll();result[label]=marks;print(label,marks,flush=True);stop(label)
try:
 for label in ('old','new'):measure(label)
finally:
 end_all()
 json.dump(result,open(f'{S}/result.json','w'),indent=1)
 for name in result.get('old',{}):print(f"{name}: old {result['old'].get(name)}, new {result.get('new',{}).get(name)}  (MB, seconds or count as named)")
sys.exit(0 if len(result)==2 else 1)
