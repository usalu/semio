#!/usr/bin/env python3
"""⏱️ What 100 new files that wait for git cost one round of the sync: today's program and the new one, each over its own folder of the memory trial (real journals, whole register).

First rename the finished memory trial's folder to `<folder>-kept`, then: TRIAL=round-cost-trial.py zsh base-trial.sh <new program> <that folder> --expect=today --old=<fb1d489b> --kept=<folder>-kept [--files=100] [--watch=300]
git stand-in: the question over the WHOLE history takes 30 s (measured on the hub 26 to 37), the one with paths goes straight to git (measured 0.1). The journals lie on this disk; over the network reading them takes longer, so the figure for today's program is a lower bound."""
import os,sys,time,json
exec(open(os.path.dirname(os.path.abspath(__file__))+'/trial-common.py',encoding='utf8').read())
kept,count,watch=option('kept'),int(option('files','100')),int(option('watch','300'))
GIT=f'{S}/git-whole-30s';open(GIT,'w').write('#!/bin/sh\ncase " $* " in *..*) ;; *" --name-only "*" -- "*) ;; *" --name-only "*) sleep 30 ;; esac\nexec /usr/bin/git "$@"\n');os.chmod(GIT,0o755)
result={}
def measure(label):
 root=f'{S}/mac';shutil.rmtree(root,ignore_errors=True);subprocess.run(['/bin/cp','-Rc',f'{kept}/{label}',root],check=True);store,tree=f'{root}/store',f'{root}/tree';O=f'{store}/v1/origins/scratch-memory'
 def act():
  try:return json.load(open(f'{O}/activity.json'))
  except (OSError,ValueError):return {}
 def rounds(name,seconds):
  end=time.time()+seconds;seen={}
  while time.time()<end and daemons[label].poll() is None:
   a=act()
   if a.get('wallMs') and 'turnMs' in a:seen[a['wallMs']]=(a['turnMs'],{k:v for k,v in (a.get('stages') or {}).items() if v>=500})
   if free()<25:raise RuntimeError('less than 25 GiB free')
   time.sleep(0.5)
  t=sorted(v[0] for v in seen.values());worst=max(seen.values(),key=lambda v:v[0],default=(0,{}))
  result[f'{label}: {name}']={'rounds seen':len(t),'middle ms':t[len(t)//2] if t else None,'longest ms':worst[0],'its stages ms':worst[1],'sent of the new files':sum(bool(events(store,'scratch-memory',f'wait-{i:03}.txt')) for i in range(count)) if 'with' in name else None}
  print(label,'|',name,'|',json.dumps(result[f'{label}: {name}']),'| running',daemons[label].poll() is None,flush=True)
 def go():
  was=act().get('wallMs');start(label,PROGRAM[label],tree,store,f'{root}/rounds.log',SEMIO_GIT=GIT);until(lambda:act().get('wallMs')!=was and act().get('stage') in ('pause','publish','hot','follow'),1800);time.sleep(60*float(option('pace','1')))
 go();rounds('without waiting files',int(120*float(option('pace','1'))))
 for i in range(count):open(f'{tree}/wait-{i:03}.txt','w').write(f'new and waiting {i}\n')
 rounds('with new files',watch);stop(label);go();rounds('with them after a restart',watch);stop(label)
try:
 for label in ('old','new'):measure(label)
finally:
 end_all();json.dump(result,open(f'{S}/round-cost.json','w'),indent=1)
