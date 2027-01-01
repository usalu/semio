#!/usr/bin/env python3
"""🧵️ Do the own unsent lines of a Mac survive when a landed file arrives there? The real texts, the program the Macs run, two scratch machines in the sandbox of base-trial.sh.

repo capacity run --memory=1024 -- env TRIAL=own-lines-trial.py zsh base-trial.sh <program> <new scratch folder> --expect=today --path=<path> --live=<file> --new=<file> --own=<name>:<file>[,<name>:<file>...]
For each own text three cases: `down` (the own text was written while the program was not running, no copy in the store), `copy` (the same, with a copy of the own text in the store) and `again` (as `down`, and the program is started once more afterwards)."""
import os,sys
T=os.path.dirname(os.path.abspath(__file__));src=open(T+'/base-trial.py',encoding='utf8').read();cut=src.index("\ntry:\n start('a')");argv=sys.argv[:];sys.argv=[argv[0],argv[1],argv[2],'--expect=today','--cases=6'];exec(src[:cut]);O=dict(a[2:].split('=',1) for a in argv[3:] if a.startswith('--') and '=' in a)
raw=lambda p:open(p,encoding='utf8',newline='').read();live,new=raw(O['live']),raw(O['new']);owns=[x.split(':',1) for x in O['own'].split(',')];folder,name=os.path.split(O['path']);out=[]
def put(t,path,text):os.makedirs(os.path.dirname(f'{S}/{t}/{path}'),exist_ok=True);open(f'{S}/{t}/{path}','w',encoding='utf8',newline='').write(text)
def read(path):
 try:return open(path,encoding='utf8',errors='replace',newline='').read()
 except OSError:return None
def case(label,own,how):
 path=f'{folder}/trial-{label}-{how}/{name}';put('a',path,live);need(lambda:read(f'{S}/b/{path}')==live,60,f'{path} reaches b');time.sleep(3);stop('b');put('b',path,own)
 if how=='copy':os.makedirs(os.path.dirname(blob(own)),exist_ok=True);open(blob(own),'w',encoding='utf8',newline='').write(own)
 elif os.path.exists(blob(own)):os.remove(blob(own))
 before=len(lost_texts('b',path));put('a',path,new);need(lambda:any(e.get('sha256')==sha(new) for e in events(path,'scratch-a')),40,'the landed text is published');start('b')
 need(lambda:read(f'{S}/b/{path}')!=own or len(lost_texts('b',path))>before,90,'b applied the landed text');time.sleep(6)
 if how=='again':stop('b');start('b');time.sleep(12)
 end=read(f'{S}/b/{path}') or '';mine=[l for l in own.splitlines() if l not in live.splitlines()];theirs=[l for l in new.splitlines() if l not in live.splitlines()];keep=sum(l in end.splitlines() for l in mine);got=sum(l in end.splitlines() for l in theirs)
 a_end=read(f'{S}/a/{path}') or '';out.append((label,how,f'{keep} of {len(mine)}',f'{got} of {len(theirs)}','yes' if end==own else 'no',"the landed one" if end==new else 'joined' if keep==len(mine) and got==len(theirs) else 'other',sha(end)[:8],f"{sum(l in a_end.splitlines() for l in theirs)} of {len(theirs)}",len(events(path,'scratch-b')),'aside: '+(', '.join(sorted({'own' if c==own else 'other' for c in lost_texts('b',path)})) or 'nothing')))
 until(lambda:events(path,'scratch-b'),20)
 if how=='down':
  put_b=events(path,'scratch-b');print('  sent by b afterwards:',label,[(str(e.get('sha256'))[:8],str(e.get('base'))[:8]) for e in put_b],flush=True)
def table(head,body):
 for r in body:print('RESULT '+' | '.join(f'{h}: {v}' if h else str(v) for h,v in zip(head,r)),flush=True)
bad=0
try:
 start('a');start('b');time.sleep(3)
 for label,file in owns:
  for how in ('down','again','copy'):case(label,raw(file),how)
except RuntimeError as error:print('THE TRIAL STOPPED:',error);bad=1
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
table(('own text of','case','own lines there',"landed lines there",'file untouched','file is','sum','landed lines at a','sent by b',''),out);sys.exit(bad or any(r[1]!='copy' and r[5]!='joined' for r in out))
