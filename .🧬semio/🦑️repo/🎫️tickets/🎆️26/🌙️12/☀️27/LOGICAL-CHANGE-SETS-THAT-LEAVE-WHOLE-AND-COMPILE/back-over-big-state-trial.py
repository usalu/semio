#!/usr/bin/env python3
"""🔙️ Going back over a REAL large state: the new program's folder from the memory trial (whole register, journals, snapshot) is stopped, then today's program runs over it, then the new one again. How long do start and stop take, does today's program read the register or begin anew, and what does it send?

First rename the finished memory trial's folder to `<folder>-kept`, then: TRIAL=back-over-big-state-trial.py zsh base-trial.sh <new program> <that folder> --expect=today --old=<fb1d489b> --kept=<folder>-kept
The folder must have the same path as in the memory trial, the register knows it. Sync stays ON for today's program here: this is the bad case, on a Mac it stays off after `back`."""
import os,sys,time,json
exec(open(os.path.dirname(os.path.abspath(__file__))+'/trial-common.py',encoding='utf8').read())
exec(open(f'{TICKET}/resident.py',encoding='utf8').read())
kept=option('kept');root=f'{S}/mac';subprocess.run(['/bin/cp','-Rc',f'{kept}/new',root],check=True)
store,tree=f'{root}/store',f'{root}/tree';O=f'{store}/v1/origins/scratch-memory';F=f'{tree}/.cache/f'
size=lambda n:os.path.getsize(f'{F}/{n}')>>20 if os.path.exists(f'{F}/{n}') else None
def js(n):
 try:return json.load(open(f'{O}/{n}'))
 except (OSError,ValueError):return {}
def lines():return sum(sum(1 for _ in open(f'{O}/segments/{n}',errors='replace')) for n in os.listdir(f'{O}/segments') if n.endswith('.jsonl')) if os.path.isdir(f'{O}/segments') else 0
def end(key):
 p=daemons.pop(key);t=time.time();p.terminate()
 try:p.wait(180);return round(time.time()-t,1)
 except subprocess.TimeoutExpired:p.kill();p.wait();return 'MORE THAN 180, killed'
def run(key,label,seconds):
 log=f'{root}/{key}.log';before=lines();t=time.time();d=start(key,PROGRAM[label],tree,store,log);high=0
 ready=until(lambda:'"event":"scan"' in (read(log) or '') or d.poll() is not None,1800);first=round(time.time()-t)
 e=time.time()+seconds
 while time.time()<e and d.poll() is None:
  high=max(high,resident(d.pid));time.sleep(2)
  if free()<25:raise RuntimeError('less than 25 GiB free')
 a=js('attest.json');print(f'{key} ({label}): first walk after {first} s ({"seen" if ready else "NOT seen"}); running {d.poll() is None}; peak {high} MB; register {size("state.ckp")} MB; ground {a.get("publishGround")}; own entries sent since the start {lines()-before}; faults {[f.get("kind") for f in a.get("faults") or []][:8]}',flush=True)
 for l in [l for l in (read(log) or '').split('\n') if any(w in l.lower() for w in ('checkpoint','register','rebuil','unreadable','refus','panic','version'))][:6]:print('   log:',l[:260])
names=sorted(os.listdir(tree))[:3];print('tree has',len(os.listdir(tree)),'folders and files at the top;',names,'; register',size('state.ckp'),'MB; entries of its own',lines(),flush=True)
try:
 seal(store,'old',digest_of(PROGRAM['old'])) if not os.path.isdir(f'{store}/v1/bootstrap/code/{digest_of(PROGRAM["old"])}') else None
 open(f'{tree}/held.txt','w').write('written while no program runs\n')
 run('1-new','new',240);print('stop of the new one:',end('1-new'),'s',flush=True)
 open(f'{tree}/held-2.txt','w').write('written between the two\n')
 run('2-old','old',420);print('stop of today\'s one:',end('2-old'),'s; sent held.txt',bool(events(store,'scratch-memory','held.txt')),', held-2.txt',bool(events(store,'scratch-memory','held-2.txt')),flush=True)
 run('3-new','new',240);print('stop of the new one:',end('3-new'),'s',flush=True)
 same=sum(1 for i in range(2000) if read(f'{tree}/d{i//1000:04}/f{i%1000:03}.txt')==f'{i}\n');print('of the 2000 own files whole:',same,'; held files whole:',read(f'{tree}/held.txt')=='written while no program runs\n',read(f'{tree}/held-2.txt')=='written between the two\n')
finally:end_all()
