"""🧰️ What the trials of the smaller sync program share; run with `exec` inside the sandbox of `base-trial.sh`: the proof of the sandbox, the two programs, seals, scratch machines and their daemons. It ends only processes it started, by the handle of each."""
import hashlib,json,os,shutil,socket,subprocess,sys,time
NEW,S=sys.argv[1],sys.argv[2]
option=lambda name,other=None:next((a.split('=',1)[1] for a in sys.argv[3:] if a.startswith(f'--{name}=')),other)
TICKET=os.path.dirname(os.path.abspath(__file__))
TODAY='fb1d489bee6b1ff43b9af8d6533f8103549c396a83b92c89f23950efc9ef9ce7'
base=open(f'{TICKET}/base-trial.py',encoding='utf8').read()
exec(base[base.index('def refused('):base.index('chosen=next(')])
exec(base[base.index('def preflight():'):base.index('if not preflight():')])
def outside():
 results=[preflight()]
 for name,target in (('create a file in the repository',os.path.expanduser('~/Documents/semio/.trial-probe')),('create a file in the home folder',os.path.expanduser('~/.trial-probe'))):
  results.append(refused(name,lambda:os.close(os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL))))
 return all(results)
if not outside():sys.exit(3)
if '--preflight-only' in sys.argv:sys.exit(0)
if (time.localtime().tm_hour==0 and 18<=time.localtime().tm_min<50):sys.exit('not between 00:18 and 00:50')
free=lambda:shutil.disk_usage('/Users').free/2**30
if free()<28:sys.exit(f'{free():.0f} GiB free, a trial starts with 28')
digest_of=lambda path:hashlib.sha256(open(path,'rb').read()).hexdigest()
OLD=option('old')
if not OLD or digest_of(OLD)!=TODAY:sys.exit('--old= must be the program the Macs run (fb1d489b)')
if open(NEW,'rb').read(4)!=b'\xcf\xfa\xed\xfe' or digest_of(NEW)==TODAY:sys.exit('the new program must be another 64 bit macOS program')
PROGRAM={}
for label,source in (('old',OLD),('new',NEW)):
 os.makedirs(f'{S}/bin/{label}');PROGRAM[label]=f'{S}/bin/{label}/repo';shutil.copy(source,PROGRAM[label]);os.chmod(PROGRAM[label],0o755)
 print(f'program {label}: {digest_of(PROGRAM[label])}')
os.makedirs(f'{S}/tmp')
def seal(store,label,digest=None):
 digest=digest or hashlib.sha256(f'trial-{label}'.encode()).hexdigest();root=f'{store}/v1/bootstrap/code/{digest}';os.makedirs(f'{root}/files/bin')
 shutil.copy(PROGRAM[label],f'{root}/files/bin/repo-darwin-aarch64')
 json.dump({"createdMs":int(time.time()*1000),"digest":digest,"moduleRoot":"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree","version":1,"files":[{"bytes":os.path.getsize(PROGRAM[label]),"executable":True,"path":"bin/repo-darwin-aarch64","sha256":digest_of(PROGRAM[label])}]},open(f'{root}/sealed.json','w'),ensure_ascii=False)
def environment(home,**more):
 os.makedirs(home,exist_ok=True)
 return {'HOME':home,'PATH':'/usr/bin:/bin','TMPDIR':f'{S}/tmp','SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_LANGUAGE':'en',**more}
def git(tree,*a):subprocess.run(['/usr/bin/git','-C',tree,'-c','user.name=t','-c','user.email=t@t','-c','commit.gpgsign=false','-c','core.hooksPath=/dev/null',*a],check=True,capture_output=True,env=environment(f'{S}/home'))
def scratch_tree(tree):
 os.makedirs(tree);git(tree,'init','-q');git(tree,'config','core.fsmonitor','false');open(f'{tree}/.gitignore','w').write('.cache/\n🧰️framework/\n');open(f'{tree}/seed.txt','w').write('seed\n');git(tree,'add','-A');git(tree,'commit','-qm','seed')
def replica(label,*a,limit=1800):
 done=subprocess.run([PROGRAM[label],'--language=en','replica',*a],env=environment(f'{S}/home'),cwd=S,capture_output=True,text=True,timeout=limit)
 if done.returncode:sys.exit(f'replica {a[0]} failed: {done.stdout[-500:]}{done.stderr[-500:]}')
daemons={};started=[]
def start(key,program,tree,store,log,home=None,**more):
 process=subprocess.Popen([program,'--language=en','replica','run','--worktree',tree,'--store',store],env=environment(home or f'{S}/home',**more),cwd=S,stdout=open(log,'a'),stderr=subprocess.STDOUT,start_new_session=True)
 daemons[key]=process;started.append((key,process));open(f'{S}/pids.txt','a').write(f'{process.pid} {key}\n');print(f'  daemon {key}: pid {process.pid}',flush=True);return process
def stop(key):
 process=daemons.pop(key);process.terminate()
 try:process.wait(30)
 except subprocess.TimeoutExpired:process.kill();process.wait()
def end_all():
 for key in list(daemons):stop(key)
 print('daemons ended:',[(key,process.pid,process.returncode) for key,process in started])
def read(path):
 try:return open(path,errors='replace').read()
 except OSError:return None
def events(store,origin,path):
 out=[];folder=f'{store}/v1/origins/{origin}/segments'
 for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
  for line in open(f'{folder}/{name}',errors='replace'):
   try:event=json.loads(line)
   except ValueError:continue
   if event.get('path')==path:out.append(event)
 return out
sha=lambda text:hashlib.sha256(text.encode()).hexdigest()
def until(condition,limit):
 begun=time.time()
 while time.time()-begun<limit:
  if condition():return True
  time.sleep(0.5)
 return False
