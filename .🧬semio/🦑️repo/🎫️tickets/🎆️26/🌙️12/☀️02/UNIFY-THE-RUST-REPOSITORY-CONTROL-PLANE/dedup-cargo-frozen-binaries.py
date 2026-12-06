from pathlib import Path
from contextlib import ExitStack
import fcntl,hashlib,json,os,shutil,stat,subprocess,sys,uuid
T=Path(__file__).resolve().parent;G=T/"🗑️generated";P=G/"entry/debug";rows=json.loads((G/"routes/deps-frozen-duplicates.json").read_text());apply=sys.argv[1:]==["--apply"]
def digest(p):
 with p.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
def facts(p):
 s=p.lstat();assert stat.S_ISREG(s.st_mode);return (s.st_dev,s.st_ino,s.st_size,stat.S_IMODE(s.st_mode),s.st_uid,s.st_gid,s.st_mtime_ns,s.st_flags,s.st_nlink)
def meta(f):return f[0],f[2],f[3],f[4],f[5],f[6],f[7]
def attr(p):
 r=subprocess.run(["xattr",str(p)],capture_output=True,check=True,text=True);return {n:subprocess.run(["xattr","-px",n,str(p)],capture_output=True,check=True).stdout for n in r.stdout.splitlines()}
def acl(p):
 r=subprocess.run(["ls","-lde",str(p)],capture_output=True,check=True,text=True);return r.stdout.splitlines()[1:]
def signature(p):return subprocess.run(["codesign","--verify",str(p)],capture_output=True).returncode==0
def version(p):return subprocess.run([str(p),"--lang=en","--version"],capture_output=True,timeout=15).returncode==0
with ExitStack() as locks:
 for n in (".cargo-lock",".cargo-build-lock",".cargo-artifact-lock"):
  q=P/n
  if q.exists():
   s=q.lstat();assert stat.S_ISREG(s.st_mode);f=locks.enter_context(os.fdopen(os.open(q,os.O_RDONLY|os.O_NOFOLLOW),"rb"));t=os.fstat(f.fileno());assert (s.st_dev,s.st_ino)==(t.st_dev,t.st_ino);fcntl.flock(f.fileno(),fcntl.LOCK_EX|fcntl.LOCK_NB)
 paths=[G/x for row in rows for x in (row["path"],row["frozen"][0]["path"])];r=subprocess.run(["lsof","-n","-F","n",*[str(p) for p in paths]],capture_output=True,text=True,timeout=30);assert r.returncode in (0,1);opened={v[1:] for v in r.stdout.splitlines() if v.startswith("n")};before=shutil.disk_usage(G).free;done=[];skipped=[]
 for row in rows:
  a=G/row["path"];b=G/row["frozen"][0]["path"];x=facts(a);y=facts(b)
  if str(a) in opened or str(b) in opened or x[8]!=1 or meta(x)!=meta(y) or attr(a)!=attr(b) or acl(a)!=acl(b):skipped.append(row["path"]);continue
  assert x[1]!=y[1] and digest(a)==row["sha256"]==digest(b) and signature(a) and signature(b) and version(a) and version(b)
  if apply:
   assert facts(a)==x and facts(b)==y
   tmp=a.with_name(a.name+".dedup-"+uuid.uuid4().hex)
   try:
    os.link(b,tmp,follow_symlinks=False);assert facts(a)==x and digest(tmp)==row["sha256"];os.replace(tmp,a)
   finally:
    if tmp.exists():tmp.unlink()
   assert facts(a)[1]==facts(b)[1] and digest(a)==row["sha256"]==digest(b) and signature(a) and signature(b) and version(a) and version(b)
  done.append({"path":row["path"],"frozen":row["frozen"][0]["path"],"sha256":row["sha256"],"oldAllocatedBytes":row["allocatedBytes"]})
  print(json.dumps({"checked":row["path"],"applied":apply}),flush=True)
 report={"applied":apply,"before":before,"after":shutil.disk_usage(G).free,"deduplicated":done,"skipped":skipped};(G/"routes/deps-frozen-dedup.json").write_text(json.dumps(report,indent=2));print(json.dumps(report),flush=True)
