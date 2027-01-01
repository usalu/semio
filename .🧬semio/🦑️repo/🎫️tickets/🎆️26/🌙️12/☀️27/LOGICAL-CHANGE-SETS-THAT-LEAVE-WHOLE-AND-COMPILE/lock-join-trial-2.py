#!/usr/bin/env python3
"""🔏️ Does a landed line join with the own unsent packages of a 3 MB lock? One case for each own text, compared as WHOLE texts (lock lines repeat, so counting single lines would lie).

TRIAL=lock-join-trial.py zsh base-trial.sh <program> <new scratch folder> --expect=today --path=<path> --live=<file> --new=<file> --owns=<folder with own-*.lock>
For each own text twice: without and with a copy of it in the store; expected is the join by git merge-file."""
import hashlib,os,re,sys
T=os.path.dirname(os.path.abspath(__file__));src=open(T+'/base-trial.py',encoding='utf8').read();cut=src.index("\ntry:\n start('a')");argv=sys.argv[:];sys.argv=[argv[0],argv[1],argv[2],'--expect=today','--cases=6'];exec(src[:cut]);O=dict(a[2:].split('=',1) for a in argv[3:] if a.startswith('--') and '=' in a)
raw=lambda p:open(p,encoding='utf8',newline='').read();live,new=raw(O['live']),raw(O['new']);folder,name=os.path.split(O['path']);L,N=live.splitlines(True),new.splitlines(True)
at=next(i for i,(x,y) in enumerate(zip(L,N)) if x!=y);assert len(N)==len(L)+1 and N[:at]+N[at+1:]==L
import subprocess
def joined(own):
 w=f'{S}/expect';os.makedirs(w,exist_ok=True)
 for k,v in (('o',own),('b',live),('t',new)):open(f'{w}/{k}','w',encoding='utf8',newline='').write(v)
 r=subprocess.run(['git','merge-file','-p','o','b','t'],cwd=w,stdout=subprocess.PIPE);return r.returncode,r.stdout.decode('utf8')
files=sorted(f for f in os.listdir(O['owns']) if f.startswith('own-'));cases={(f[4:-5],how):raw(O['owns']+'/'+f) for f in files for how in ('no-copy','copy')}
def put(t,path,text):os.makedirs(os.path.dirname(f'{S}/{t}/{path}'),exist_ok=True);open(f'{S}/{t}/{path}','w',encoding='utf8',newline='').write(text)
def read(path):
 try:return open(path,encoding='utf8',errors='replace',newline='').read()
 except OSError:return None
bad=0
try:
 start('a');start('b');time.sleep(3)
 for (label,how),own in cases.items():
  clash,want=joined(own);label=f'{label}-{how}';path=f'{folder}/trial-{label}/{name}';put('a',path,live);need(lambda:read(f'{S}/b/{path}')==live,120,f'{path} reaches b');time.sleep(3);stop('b');put('b',path,own)
  if how=='copy':os.makedirs(os.path.dirname(blob(own)),exist_ok=True);open(blob(own),'w',encoding='utf8',newline='').write(own)
  elif os.path.exists(blob(own)):os.remove(blob(own))
  before=len(lost_texts('b',path));put('a',path,new);need(lambda:any(e.get('sha256')==sha(new) for e in events(path,'scratch-a')),90,'the landed lock is published');start('b')
  need(lambda:read(f'{S}/b/{path}')!=own or len(lost_texts('b',path))>before,180,'b dealt with the landed lock');time.sleep(10);end=read(f'{S}/b/{path}') or ''
  names=lambda t:set(t.split('[[package]]\n')[1:])
  left=len((names(own)-names(live))&names(end));of=len(names(own)-names(live));toml='has conflict marks' if re.search('(?m)^(<<<<<<<|>>>>>>>)',end) else 'has no conflict marks'
  verdict='JOINS: exactly own plus landed' if end==want else 'own text untouched, landed line NOT there' if end==own else 'OWN LINES LOST: the landed text whole' if end==new else 'OTHER TEXT'
  until(lambda:events(path,'scratch-b'),30);back=read(f'{S}/a/{path}') or ''
  print(f'RESULT {label} | own bytes added {len(own.encode())-len(live.encode())} | {verdict} | own or changed packages there unchanged {left} of {of} | {toml} | sent back by b {len(events(path,"scratch-b"))} | a then holds '+('the joined text' if back==want else 'the own text WITHOUT the landed line' if back==own else 'the landed text' if back==new else 'another text'),flush=True);print('   git merge-file says',clash,'conflicts | own text set aside whole:',own in [open(f,encoding='utf8',newline='').read() if os.path.isfile(str(f)) else f for f in lost_texts('b',path)],flush=True)
except RuntimeError as error:print('THE TRIAL STOPPED:',error);bad=1
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
sys.exit(bad)
