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
 def unsealed(t):
  seal=f'{root}/sealed.json';os.chmod(seal,0)
  try:
   start(t);need(lambda:json.load(open(f'{S}/store/v1/origins/scratch-{t}/attest.json')).get('publishGround')=='unsealed',60,'b says unsealed')
  finally:os.chmod(seal,0o644)
 for label,how in (('A-other-places','running'),('A-other-places','started-again'),('B-has-the-same-line','running'),('C-other-line-beside-it','running')):
  own=raw(O['owns']+f'/own-{label}.lock');clash,want=joined(own);label=f'{label}-{how}';path=f'{folder}/trial-{label}/{name}';put('a',path,live);need(lambda:read(f'{S}/b/{path}')==live,120,f'{path} reaches b');time.sleep(3)
  if how=='running':
   stop('b');unsealed('b');time.sleep(5);put('b',path,own);time.sleep(25)
  else:stop('b');put('b',path,own)
  print('   copy of the own text in the store before the landing:',os.path.exists(blob(own)),'| own text in place:',read(f'{S}/b/{path}')==own,flush=True)
  put('a',path,new);need(lambda:any(e.get('sha256')==sha(new) for e in events(path,'scratch-a')),90,'the landed lock is published')
  if how!='running':unsealed('b')
  until(lambda:read(f'{S}/b/{path}')!=own or len(lost_texts('b',path))>0,90);time.sleep(8);end=read(f'{S}/b/{path}') or ''
  verdict='JOINS: exactly own plus landed' if end==want else 'own text untouched, landed line NOT there' if end==own else 'REPLACED: the landed text whole' if end==new else 'OTHER TEXT'
  print(f'RESULT receive-only Mac, {label} | {verdict} | sent by b {len(events(path,"scratch-b"))} | own text set aside whole: {any((open(f,encoding="utf8",newline="").read() if len(str(f))<4096 and os.path.isfile(str(f)) else f)==own for f in lost_texts("b",path))}',flush=True)
  stop('b');start('b');time.sleep(3)
except RuntimeError as error:print('THE TRIAL STOPPED:',error);bad=1
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
sys.exit(bad)
