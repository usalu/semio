"""🪢 Public generic nested command and disk-Warden fallback."""
from pathlib import Path
import hashlib,json,os,re,signal,subprocess,sys,tempfile,time
T=Path(__file__).resolve().parent;G=T/"🗑️generated";V=json.loads((T/"nested-generic-child-cases.json").read_bytes());W=Path.cwd().resolve()
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def rows(gate):return [json.loads(p.read_bytes()) for p in (gate/"grants").glob("*.json")]
def profiles(text):return [(int(m.group(1)),m.group(0)) for m in re.finditer(r"(?ms)^#repo-profile\tversion=1\tpid=(\d+)\tunit=ms\n.*?^#total[^\n]*",text)]
def outer():
 cli,lang,root=sys.argv[2:5];gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"]);job=os.environ.get("SEMIO_SCHEDULED_JOB");rid=os.environ.get("SEMIO_RUN_ID");rdir=os.environ.get("SEMIO_RUN_DIRECTORY");grant=os.environ.get("SEMIO_HOST_CAPACITY_GRANT");plan=json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN","null"))
 assert job and rid and rdir and grant and plan and plan["id"]==grant
 rec=json.loads((Path(rdir)/"run.json").read_text());assert rec["id"]==rid and rec["state"]=="running";sched=Path(os.environ["SEMIO_SCHEDULER_DIRECTORY"]);assert job.encode() in b"".join(p.read_bytes() for p in (sched/"state.json",sched/"log.ndjson") if p.exists());assert len(rows(gate))==1 and rows(gate)[0]["id"]==grant
 prefix=[cli,"--repo",root,"--lang="+lang];command=[*prefix,"capacity","run","--memory=32","--cpu=1","--",sys.executable,"-c","print("+repr(V["stdout"].rstrip("\n"))+")"]
 path=gate/"warden/disk-watermark.json";assert not path.exists()
 run=subprocess.run(command,capture_output=True,text=True,timeout=60);assert run.returncode==0 and run.stdout==V["stdout"],(run.returncode,run.stdout,run.stderr[-5000:]);groups=profiles(run.stderr);native=[(p,b) for p,b in groups if "capacity.native.inherited-schedule" in b]
 if os.environ.get("SEMIO_PROOF_NATIVE_GENERIC")=="1":assert len(native)==1 and all(p!=native[0][0] or "door.runtime" not in b for p,b in groups),(groups,run.stderr)
 state={"version":1,"atMs":int(time.time()*1000),"pid":os.getpid(),"mode":"enforce","enabled":True,"platform":"darwin" if sys.platform=="darwin" else "linux","source":"default","level":"hard","gc":{"state":"idle"},"counters":{"started":0,"escalated":0,"cancelled":0,"failed":0,"futile":0}}
 path.parent.mkdir(exist_ok=True);path.write_text(json.dumps(state),encoding="utf8");check=subprocess.run([cli,"--repo",root,"--lang="+lang,"tools","exec","--light","bun","--",str(T/"verify-disk-warden-state.mjs"),root,str(path.parent)],capture_output=True,text=True,timeout=30);assert check.returncode==0 and "valid-fresh" in check.stdout,(check.returncode,check.stderr)
 with tempfile.TemporaryFile(mode="w+",dir=G) as out,tempfile.TemporaryFile(mode="w+",dir=G) as err:
  child=subprocess.Popen(command,stdout=out,stderr=err,text=True);time.sleep(2);waiting=child.poll() is None
  if waiting:child.send_signal(signal.SIGINT)
  code=child.wait(timeout=20);out.seek(0);stdout=out.read();err.seek(0);stderr=err.read()
  groups2=profiles(stderr);runtime=[(p,b) for p,b in groups2 if "door.runtime" in b]
  assert runtime and not any("capacity.native.inherited-schedule" in b for _,b in groups2),(code,stderr)
  if waiting:assert code==130 and not stdout and "[disk]" in stderr,(code,stdout,stderr[-5000:])
  else:assert code==0 and stdout==V["stdout"],(code,stdout,stderr[-5000:])
 assert [r["id"] for r in rows(gate)]==[grant] and not list((gate/"queue").glob("*.json"));after=json.loads((Path(rdir)/"run.json").read_text());assert after["id"]==rid and after["pid"]==rec["pid"] and after["state"]=="running"
 print(json.dumps({"language":lang,"noWarden":{"exit":run.returncode,"native":bool(native),"profiles":[{"pid":p,"runtime":"door.runtime" in b,"nested":"capacity.native.inherited-schedule" in b} for p,b in groups]},"freshDiskWarden":{"valid":True,"nestedRuntime":True,"waited":waiting,"exit":code}}));sys.exit(7)
if sys.argv[1]=="outer":outer()
if sys.argv[1]!="verify" or len(sys.argv)!=4:raise SystemExit("usage: verify-nested-generic-child.py verify REPO ACTOR")
cli,actor=[Path(x).resolve(strict=True) for x in sys.argv[2:]];digests={str(x):sha(x) for x in (cli,actor)};results=[]
with tempfile.TemporaryDirectory(prefix="native-generic-",dir=G) as tmp:
 for lang in V["languages"]:
  scope=Path(tmp)/lang;scope.mkdir();gate=scope/"gate";subprocess.run([actor,"--init",gate],check=True)
  env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"scheduler"),SEMIO_LANGUAGE=lang,SEMIO_REPO_PROFILE="1")
  prefix=[str(cli),"--repo",str(W),"--lang="+lang];cmd=[*prefix,"capacity","run","--memory=64","--cpu=1","--",*prefix,"tools","exec","--light","python","--",str(Path(__file__).resolve()),"outer",str(cli),lang,str(W)]
  run=subprocess.run(cmd,cwd=scope,env=env,capture_output=True,text=True,timeout=120);assert run.returncode==7,(lang,run.returncode,run.stderr[-10000:]);results.append(json.loads(run.stdout));assert not rows(gate) and not list((gate/"queue").glob("*.json"))
assert digests=={str(x):sha(x) for x in (cli,actor)};print(json.dumps({"version":1,"subjects":digests,"results":results}))
