#!/usr/bin/env python3
"""👀️ Watches one worker during the trial of a new daemon binary, read only: `trial-watch.py <origin> [rounds]`. Exit 0 all rounds good, 1 go back."""
import json,os,subprocess,sys,time
__import__('os').environ['SEMIO_REPO_SELF_REINSTALL']='off'
origin,rounds=sys.argv[1],int(sys.argv[2]) if len(sys.argv)>2 else 30
root='/Users/ueli/Documents/semio';first=None;bad={}
def status():
 try:
  out=subprocess.run(['repo','fleet','mesh','call',origin,'status','--json'],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,cwd=root,env={**os.environ,'SEMIO_LANGUAGE':'en'},timeout=90).stdout
  row=json.loads(out);return row['result'] if row.get('ok') else None
 except (subprocess.TimeoutExpired,ValueError,KeyError):return None
for number in range(rounds):
 started=time.time();s=status();signs={}
 if s is None:signs['the machine does not answer (network, sleep or frozen services)']=1
 else:
  boot=s['boot'];state,facts,daemon=boot['state'],boot['facts'],boot['daemon'];beat=facts.get('beat') or {};lost=facts.get('lost') or {}
  if first is None:first={'files':lost.get('files',0),'exits':list(boot.get('exits',[])),'sha':boot['gate']['sha256']}
  if state['phase']=='consent-pending':signs['macOS waits for a permission: '+str(state.get('reason'))]=1
  elif state['phase']!='running':signs['the start program is in phase '+state['phase']]=1
  if not daemon['alive']:signs['the daemon is not running']=1
  elif beat.get('ageMs',10**9)>60000:signs['the daemon is silent']=1
  if (facts.get('ready') or {}).get('waiting'):signs['the daemon is not ready']=1
  if not daemon['native']:signs['the script daemon runs instead of the binary']=1
  if boot['gate']['sha256']!=first['sha']:signs['the installed binary changed']=1
  print(time.strftime('%H:%M:%S'),boot['gate']['sha256'][:8],state['phase'],'heartbeat',round(beat.get('ageMs',-1)/1000,1),'s | replaced copies kept since start:',lost.get('files',0)-first['files'],'| ends:',boot.get('exits',[])[-2:],flush=True)
 bad={k:bad.get(k,0)+1 for k in signs}
 for k,n in bad.items():print('   !',k,f'({n} in a row)',flush=True)
 if any(n>=3 for n in bad.values()):print('GO BACK',flush=True);sys.exit(1)
 if number+1<rounds:time.sleep(max(0,110-(time.time()-started)))
