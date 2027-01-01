#!/usr/bin/env python3
"""🧲️ Does a RUNNING sync take a copy of another program that appears in the store while it runs? The three programs of the running machines, each installed as on a Mac.

TRIAL=takers-trial.py zsh base-trial.sh <new program> <new scratch folder> --expect=today --old=<fb1d489b> --m16=<bffcd01e> --hub=<b39454b6> [--watch=1500] [--control=2400]
The copy is laid 120 s after they started, newer than all of them, under the program's own sum (as planned for the first Mac); nobody may take it. Then one service restart each with the copy lying there. Control: our source is put into all folders and a copy lies under ITS name: then each must take it, or the watch proves nothing."""
import os,sys,time,json
T0=os.path.dirname(os.path.abspath(__file__));src=open(T0+'/program-trial.py',encoding='utf8').read();exec(src[:src.index('def spread_setup():')])
NAMES={'old':PROGRAM['old'],'m16':option('m16'),'hub':option('hub')};SUM={k:digest_of(v) for k,v in NAMES.items()};NEWSUM=digest_of(PROGRAM['new']);print({k:v[:8] for k,v in SUM.items()},'new',NEWSUM[:8])
root=f'{S}/takers';store=f'{root}/store';os.makedirs(root);trees={k:f'{root}/tree-{k}' for k in NAMES}
def mark(k,ours):
 p=f'{trees[k]}/🧰️framework/marker.rs';os.makedirs(os.path.dirname(p),exist_ok=True);open(p,'w').write(f'// ours: {ours}\n')
def entry(k):return f'{root}/entry-{k}/native'
def state(k):return digest_of(f'{entry(k)}/repo'),(read(f'{entry(k)}/repo.digest') or '').strip()
def says(k):
 try:a=json.load(open(f'{store}/v1/origins/scratch-{k}/attest.json'));return a['code'][:8],(a.get('pending') or {}).get('code','')[:8],a.get('publishGround')
 except (OSError,ValueError):return None
def go(k):start(f'takers-{k}',f'{entry(k)}/repo',trees[k],store,f'{root}/{k}.log',home=f'{root}/home-{k}',SEMIO_FLEET_ENTRY_DIR=f'{root}/entry-{k}',SEMIO_FLEET_RESTART_STABLE_MS='5000')
def watch(seconds,what):
 until_=time.time()+seconds;changed={}
 while time.time()<until_:
  for k in NAMES:
   if k in changed:continue
   if state(k)!=was[k]:changed[k]=f'installed file or digest changed at {time.strftime("%T")}'
   elif daemons[f'takers-{k}'].poll() is not None:changed[k]=f'ended with {daemons[f"takers-{k}"].returncode} at {time.strftime("%T")}'
  time.sleep(5)
 for k in NAMES:print(f'RESULT {what} | {k} {SUM[k][:8]} | {changed.get(k,"nothing taken, same program runs")} | says (runs, waits for, ground) {says(k)}',flush=True)
 return changed
bad=0
try:
 first=True
 for k in NAMES:
  scratch_tree(trees[k]);mark(k,'no')
  replica('old',*(['seed'] if first else ['join']),'--group','g1','--origin',f'scratch-{k}','--store',store,'--worktree',trees[k]);first=False
 for k in NAMES:
  os.makedirs(entry(k));shutil.copy(NAMES[k],f'{entry(k)}/repo');os.chmod(f'{entry(k)}/repo',0o755);open(f'{entry(k)}/repo.digest','w').write(native_digest(trees[k])+'')
  PROGRAM[k]=NAMES[k];seal(store,k);go(k)
 was={k:state(k) for k in NAMES};time.sleep(120);print('before the copy comes:',{k:says(k) for k in NAMES},flush=True)
 seal(store,'new',NEWSUM);print('copy laid under the sum of the program at',time.strftime('%T'),flush=True)
 bad|=bool(watch(int(option('watch','1500')),'copy lies there'))
 for k in NAMES:
  if f'takers-{k}' in daemons:stop(f'takers-{k}')
  go(k)
 time.sleep(30);bad|=bool(watch(420,'after a restart with the copy there'))
 for k in NAMES:mark(k,'yes')
 seal(store,'new',native_digest(trees['old']));print('CONTROL: our source in all folders, a copy under its name, at',time.strftime('%T'),flush=True)
 took={};until_=time.time()+int(option('control','2400'))
 while time.time()<until_ and len(took)<len(NAMES):
  for k in NAMES:
   if k not in took and state(k)[0]==NEWSUM:took[k]=time.strftime('%T')
  time.sleep(5)
 for k in NAMES:print(f'RESULT control | {k} | '+(f'took the program at {took[k]}' if k in took else 'did NOT take it: the watch proves less for this one')+f' | says {says(k)}',flush=True)
finally:end_all()
sys.exit(1 if bad else 0)
