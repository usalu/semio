#!/usr/bin/env python3
"""🌱️ Two scratch replica daemons on temporary folders: a new file under a slow git, a reassert-queue row, and what the receiver applies."""
import hashlib,json,os,shutil,signal,subprocess,sys,time
binary,S,phase=sys.argv[1],sys.argv[2],sys.argv[3]
shutil.rmtree(S,ignore_errors=True)
for d in ('home','a','b','shim','store/v1/native/darwin-aarch64/x'):os.makedirs(f'{S}/{d}')
B=f'{S}/store/v1/native/darwin-aarch64/x/repo';shutil.copy(binary,B);os.chmod(B,0o755)
raw=open(B,'rb').read();d=hashlib.sha256(b'scratch').hexdigest();root=f'{S}/store/v1/bootstrap/code/{d}'
os.makedirs(f'{root}/files/bin');shutil.copy(B,f'{root}/files/bin/repo-darwin-aarch64')
json.dump({"createdMs":1,"digest":d,"moduleRoot":"m","version":1,"files":[{"bytes":len(raw),"executable":True,"path":"bin/repo-darwin-aarch64","sha256":hashlib.sha256(raw).hexdigest()}]},open(f'{root}/sealed.json','w'))
open(f'{S}/shim/git','w').write(f'#!/bin/sh\nif [ -e {S}/slow ]; then case " $* " in *" log "*|*" rev-list "*|*" cat-file "*|*" ls-tree "*) echo "slow $*" >> {S}/git.log; exec /bin/sleep 15;; esac; fi\nexec /usr/bin/git "$@"\n');os.chmod(f'{S}/shim/git',0o755)
env={'HOME':f'{S}/home','PATH':f'{S}/shim:/usr/bin:/bin','TMPDIR':S}
def git(t,*a):subprocess.run(['/usr/bin/git','-C',f'{S}/{t}','-c','user.name=t','-c','user.email=t@t','-c','commit.gpgsign=false','-c','core.hooksPath=/dev/null',*a],check=True,capture_output=True,env=env)
for t in 'ab':
 git(t,'init','-q');open(f'{S}/{t}/.gitignore','w').write('.cache/\n');open(f'{S}/{t}/seed.txt','w').write('seed\n');git(t,'add','-A');git(t,'commit','-qm','seed')
def rep(*a):return subprocess.run([B,'--language=en','replica',*a],env=env,cwd=S,capture_output=True,text=True,timeout=30)
rep('seed','--group','g1','--origin','scratch-a','--store',f'{S}/store','--worktree',f'{S}/a');rep('join','--group','g1','--origin','scratch-b','--store',f'{S}/store','--worktree',f'{S}/b')
procs={}
def start(t):procs[t]=subprocess.Popen(['/usr/bin/nice','-n','10',B,'--language=en','replica','run','--worktree',f'{S}/{t}','--store',f'{S}/store'],env=env,cwd=S,stdout=open(f'{S}/{t}.log','w'),stderr=subprocess.STDOUT,start_new_session=True)
def read(p):
 try:return open(p,errors='replace').read()
 except OSError:return None
def put(t,path,text):
 os.makedirs(os.path.dirname(f'{S}/{t}/{path}'),exist_ok=True);open(f'{S}/{t}/{path}','w').write(text)
sha=lambda x:hashlib.sha256(x.encode()).hexdigest()
def row(t,path,base=None):
 r={"version":1,"path":path,"sha256":sha(read(f'{S}/{t}/{path}')),"base":base or sha('semio:created:v1\n'+path),"hlc":"created"}
 os.makedirs(f'{S}/{t}/.cache/f',exist_ok=True);open(f'{S}/{t}/.cache/f/reassert-queue.jsonl','a').write(json.dumps(r,separators=(',',':'))+'\n')
def events(path=None,o=None):
 out=[]
 for who in ([o] if o else ['scratch-a','scratch-b']):
  dirn=f'{S}/store/v1/origins/{who}/segments'
  for f in sorted(os.listdir(dirn)) if os.path.isdir(dirn) else []:
   for line in open(f'{dirn}/{f}',errors='replace'):
    try:e=json.loads(line)
    except ValueError:continue
    if path is None or e.get('path')==path:out.append((who,e))
 return out
def until(cond,limit):
 t=time.time()
 while time.time()-t<limit:
  if cond():return round(time.time()-t,2)
  time.sleep(0.05)
 return None
def show(path):
 for who,e in events(path):print('   event',who,json.dumps({k:(v[:10] if k in('sha256','base') and v else v) for k,v in e.items() if k not in('version','path','bytes','executable')}))
def cache(t,name):
 x=read(f'{S}/{t}/.cache/f/{name}');return x.strip()[:900] if x else None
def lost(t):
 out=[]
 for dp,_,fs in os.walk(f'{S}/{t}/.cache/f/lost'):out+=[os.path.relpath(os.path.join(dp,f),f'{S}/{t}/.cache/f/lost')+'='+repr(read(os.path.join(dp,f))[:40]) for f in fs if not f.endswith('.jsonl')]
 return out
try:
 start('a');start('b');time.sleep(3)
 put('a','ctl.txt','ctl\n');print('control, git answers: new file reaches b after',until(lambda:read(f'{S}/b/ctl.txt')=='ctl\n',20),'s');show('ctl.txt')
 exec(open(f'{os.path.dirname(os.path.abspath(__file__))}/created-scratch-{phase}.py').read())
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
 time.sleep(0.3)
 left=subprocess.run(['/bin/ps','-axo','pid,command'],capture_output=True,text=True).stdout
 print('processes left that name the scratch folder:',[l for l in left.splitlines() if S in l and 'created-scratch.py' not in l])
