from pathlib import Path
from contextlib import ExitStack
import collections,fcntl,json,os,shutil,stat,subprocess,sys,time,uuid
T=Path(__file__).resolve().parent;G=T/"🗑️generated";P=G/"entry/debug";D=P/"incremental";apply=sys.argv[1:]==["--apply"];cutoff=time.time()-7200;before=shutil.disk_usage(P).free;target=before+int(1.6*1024**3)
blocked=("repo_cli","dashboard","capacity","scheduler","build_unit","filesystem_workspace","schema_validator","build_script_build","repo_graph","repo_stage","repo_mcp","repo_cache","repo_model","repo_events","repo_test","repo_fleet","repo_tree","repo_workspace","repo_task_cache","repo_cas","repo_task")
def stable(p):return p.is_dir() and not p.is_symlink() and not os.path.ismount(p)
def guard(stack,p):
 s=p.lstat();assert stat.S_ISREG(s.st_mode);fd=os.open(p,os.O_RDONLY|os.O_NOFOLLOW);f=stack.enter_context(os.fdopen(fd,"rb"));t=os.fstat(fd);assert (s.st_dev,s.st_ino)==(t.st_dev,t.st_ino);fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
with ExitStack() as locks:
 for n in (".cargo-lock",".cargo-build-lock",".cargo-artifact-lock"):
  q=P/n
  if q.exists():guard(locks,q)
 assert stable(D) and D.resolve()==D
 probe=subprocess.run(["lsof","-n","-F","n","+D",str(D)],capture_output=True,text=True,timeout=60)
 if probe.returncode not in (0,1):raise RuntimeError("lsof unavailable")
 opened=[line[1:] for line in probe.stdout.splitlines() if line.startswith("n")]
 groups=collections.defaultdict(list)
 for p in D.iterdir():
  if stable(p):groups[p.name.rsplit("-",1)[0]].append(p)
 candidates=[]
 for family,dirs in groups.items():
  if family=="repo" or any(x in family for x in blocked):continue
  dirs.sort(key=lambda x:x.stat().st_mtime,reverse=True)
  for p in dirs[1:]:
   if p.stat().st_mtime>=cutoff:continue
   for s in p.glob("s-*"):
    if not stable(s) or s.name.endswith("-working") or any(v.startswith(str(s)+"/") for v in opened):continue
    rows=[]
    for root,dirs,files in os.walk(s,followlinks=False):
     for name in dirs+files:rows.append(os.lstat(os.path.join(root,name)))
    if not rows or any(x.st_dev!=D.stat().st_dev or stat.S_ISLNK(x.st_mode) for x in rows if not stat.S_ISDIR(x.st_mode)) or max(x.st_mtime for x in rows)>=cutoff:continue
    candidates.append((max(x.st_mtime for x in rows),s,sum(x.st_blocks*512 for x in rows if x.st_nlink==1),(s.stat().st_dev,s.stat().st_ino)))
 candidates.sort();result=[]
 for m,s,size,identity in candidates:
  if apply and shutil.disk_usage(P).free>=target:break
  lock=s.with_name(s.name.rsplit("-",1)[0]+".lock")
  try:guard(locks,lock)
  except (FileNotFoundError,BlockingIOError):continue
  if not stable(s) or (s.stat().st_dev,s.stat().st_ino)!=identity or max([s.stat().st_mtime]+[x.lstat().st_mtime for x in s.rglob("*")])>=cutoff:continue
  result.append({"path":str(s.relative_to(G)),"allocatedBytes":size,"mtime":m})
  if apply:
   retired=G/("retired-inc-"+uuid.uuid4().hex);s.rename(retired);shutil.rmtree(retired)
 print(json.dumps({"applied":apply,"before":before,"after":shutil.disk_usage(P).free,"allocated":sum(x["allocatedBytes"] for x in result),"sessions":result}))
