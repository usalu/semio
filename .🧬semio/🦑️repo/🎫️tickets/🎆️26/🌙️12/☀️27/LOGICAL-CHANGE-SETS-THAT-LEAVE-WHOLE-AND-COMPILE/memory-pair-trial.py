#!/usr/bin/env python3
"""🐘️ Resident memory of the program of the Macs and of the smaller one, one after the other on the same copy of the real journals.

TRIAL=memory-pair-trial.py zsh base-trial.sh <new program> <new scratch folder> --old=<fb1d489b program> [--journals=/Users/Shared/semio-store/v1/origins] [--paths=2000] [--idle=600]
The Mac joins once, with today's program; each program then starts over a copy of that state at the same path, as the new one does on a real Mac. Each program first receives only (no seal in its scratch store), then finds its seal and 50 new files, which makes it ask the journals about them, then idles. The newest snapshot of the store (the whole state, about 1.1 million entries) lies beside the journals, as on a Mac; the files themselves do not, so both programs wait for them. It stops when less than 25 GiB stay free. Control: today's program must rest where it rests on the Macs.
"""
import os,sys,time
exec(open(os.path.dirname(os.path.abspath(__file__))+'/trial-common.py',encoding='utf8').read())
exec(open(f'{TICKET}/resident.py',encoding='utf8').read())
pace=float(option('pace','1'))
journals,count,idle=option('journals','/Users/Shared/semio-store/v1/origins'),int(option('paths','2000')),int(option('idle','600'))
size=sum(os.path.getsize(os.path.join(r,f)) for r,_,fs in os.walk(journals) for f in fs)/2**30
print(f'journals {size:.2f} GiB, {free():.0f} GiB free, {count} scratch files per program')
if free()-3*size-1<28:sys.exit('fewer than 28 GiB would stay free')
os.makedirs(f'{S}/journals')
for origin in sorted(os.listdir(journals)):
 if origin.startswith('.') or not os.path.isdir(f'{journals}/{origin}/segments'):continue
 os.makedirs(f'{S}/journals/{origin}');subprocess.run(['/bin/cp','-Rc',f'{journals}/{origin}/segments',f'{S}/journals/{origin}/segments'],check=True)
 for name in ('home.json','head.json','heads.json','attest.json','protocol.json','retired.json'):
  try:shutil.copyfile(f'{journals}/{origin}/{name}',f'{S}/journals/{origin}/{name}')
  except OSError:pass
shots=f'{os.path.dirname(journals)}/snapshots';newest=max(((name.split('.')[0],origin,name) for origin in os.listdir(shots) if os.path.isdir(f'{shots}/{origin}') for name in os.listdir(f'{shots}/{origin}') if name.endswith('.json') and not name.startswith('.')))
os.makedirs(f'{S}/snapshots/{newest[1]}');subprocess.run(['/bin/cp','-c',f'{shots}/{newest[1]}/{newest[2]}',f'{S}/snapshots/{newest[1]}/{newest[2]}'],check=True)
print('snapshot',newest[1],newest[2],os.path.getsize(f'{S}/snapshots/{newest[1]}/{newest[2]}')>>20,'MB',flush=True)
result={}
root=f'{S}/mac';store,tree=f'{root}/store',f'{root}/tree'
def join_once():
 os.makedirs(f'{store}/v1');subprocess.run(['/bin/cp','-Rc',f'{S}/journals',f'{store}/v1/origins'],check=True)
 subprocess.run(['/bin/cp','-Rc',f'{S}/snapshots',f'{store}/v1/snapshots'],check=True);shutil.copyfile(f'{os.path.dirname(journals)}/compaction.json',f'{store}/v1/compaction.json')
 scratch_tree(tree)
 for index in range(count):
  folder=f'{tree}/d{index//1000:04}';os.makedirs(folder,exist_ok=True);open(f'{folder}/f{index%1000:03}.txt','w').write(f'{index}\n')
 began=time.time();replica('old','join','--group','g1','--origin','scratch-memory','--store',store,'--worktree',tree,limit=7200);print('joined after',int(time.time()-began),'s',time.strftime('%T'),flush=True)
 os.rename(root,f'{S}/joined')
def measure(label):
 subprocess.run(['/bin/cp','-Rc',f'{S}/joined',root],check=True);open(f'{S}/now','w').write(label)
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
  sample(3600,lambda:'"event":"scan"' in (read(log) or ''))
  marks['receive only, to the first walk: peak']=peak;marks['receive only, 120 s later']=sample(120*pace)[1];marks['seconds to the first walk']=int(time.time()-begun-120*pace)
  seal(store,label)
  for index in range(50):open(f'{tree}/later-{index:02}.txt','w').write(f'later {index}\n')
  marks['sealed with 50 new files: peak']=sample(420*pace)[0];marks['new files sent']=sum(bool(events(store,'scratch-memory',f'later-{index:02}.txt')) for index in range(50))
  marks[f'after {idle//60} idle minutes']=sample(idle*pace)[1]
  marks['own register, MB']=sum(os.path.getsize(f'{tree}/.cache/f/{n}')>>20 for n in ('state.ckp',) if os.path.exists(f'{tree}/.cache/f/{n}'))
 finally:
  marks['peak']=peak;marks['exit before the end']=daemon.poll();result[label]=marks;print(label,marks,flush=True);stop(label);os.rename(root,f'{S}/{label}')
try:
 join_once()
 for label in ('old','new'):measure(label)
finally:
 end_all()
 json.dump(result,open(f'{S}/result.json','w'),indent=1)
 for name in result.get('old',{}):print(f"{name}: old {result['old'].get(name)}, new {result.get('new',{}).get(name)}  (MB, seconds or count as named)")
rest=result.get('old',{}).get(f'after {idle//60} idle minutes') or 0;like=2300<=rest<=3600
print(f"CONTROL: today's program rests at {rest} MB; on the Macs it rests at 2600 to 3200: "+('the trial stands for a Mac' if like else 'THE TRIAL DOES NOT STAND FOR A MAC, its figures do not count'))
sys.exit(0 if len(result)==2 and like else 1)
