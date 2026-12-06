"""🪢 Public nested scheduling and inherited live-grant integration."""
from pathlib import Path
import hashlib,json,os,re,subprocess,sys,tempfile
T=Path(__file__).resolve().parent;G=T/"🗑️generated";V=json.loads((T/"nested-schedule-public-cases.json").read_text());W=Path.cwd().resolve()
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def rows(gate):return [json.loads(p.read_bytes()) for p in (gate/"grants").glob("*.json")]
def profiles(stderr):
 return [(int(m.group(1)),m.group(0)) for m in re.finditer(r"(?ms)^#repo-profile\tversion=1\tpid=(\d+)\tunit=ms\n.*?^#total[^\n]*",stderr)]
def outer():
 cli,lang,root=sys.argv[2:5];gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"]);job=os.environ.get("SEMIO_SCHEDULED_JOB");run_id=os.environ.get("SEMIO_RUN_ID");run_dir=os.environ.get("SEMIO_RUN_DIRECTORY");grant=os.environ.get("SEMIO_HOST_CAPACITY_GRANT");plan=json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN","null"))
 assert job and run_id and run_dir and Path(run_dir).is_dir() and grant and plan and plan["id"]==grant,(job,run_id,run_dir,grant,plan)
 record=json.loads((Path(run_dir)/"run.json").read_text());assert record["id"]==run_id and record["state"]=="running"
 scheduler=Path(os.environ["SEMIO_SCHEDULER_DIRECTORY"]);wire=b"".join(p.read_bytes() for p in (scheduler/"state.json",scheduler/"log.ndjson") if p.exists());assert job.encode() in wire, "scheduled job absent from physical store"
 original=rows(gate);assert len(original)==1 and original[0]["id"]==grant and original[0]["reservedMegabytes"]>=V["outerMemory"]
 prefix=[cli,"--repo",root,"--lang="+lang];out=[]
 for case in V["cases"]:
  e=dict(os.environ)
  if case["corruptGrant"]:e["SEMIO_HOST_CAPACITY_GRANT"]="wrong_grant_123"
  command=[*prefix,"capacity","run","--memory="+str(case["memory"]),"--cpu=1","--",*prefix,"--version"]
  run=subprocess.run(command,cwd=Path.cwd(),env=e,capture_output=True,text=True,timeout=60)
  groups=profiles(run.stderr);native=[(pid,body) for pid,body in groups if "capacity.native.inherited-schedule" in body]
  if case["success"]:
   assert run.returncode==0 and run.stdout.strip(),(case,run.returncode,run.stdout,run.stderr[-15000:])
  else:assert run.returncode!=0 and not run.stdout,(case,run.returncode,run.stdout,run.stderr[-15000:])
  if os.environ.get("SEMIO_PROOF_NATIVE_NESTED")=="1":assert len(native)==1 and all(pid!=native[0][0] or "door.runtime" not in body for pid,body in groups),(case,groups,run.stderr[-15000:])
  after=json.loads((Path(run_dir)/"run.json").read_text());assert after["id"]==run_id and after["state"]=="running" and after["pid"]==record["pid"]
  assert [x["id"] for x in rows(gate)]==[grant] and not list((gate/"queue").glob("*.json")),case
  out.append({"name":case["name"],"exit":run.returncode,"nativeNested":bool(native),"nativePid":native[0][0] if native else None,"profiles":[{"pid":pid,"runtime":"door.runtime" in text,"nested":"capacity.native.inherited-schedule" in text} for pid,text in groups]})
 print(json.dumps({"language":lang,"grant":grant,"scheduledJobObserved":True,"inheritedRunRecordObserved":True,"cases":out}),flush=True);sys.exit(7)
if sys.argv[1]=="outer":outer()
if sys.argv[1]!="verify" or len(sys.argv)!=4:raise SystemExit("usage: verify-native-nested-schedule.py verify REPO ACTOR")
cli,actor=[Path(x).resolve(strict=True) for x in sys.argv[2:]];digests={str(x):sha(x) for x in (cli,actor)};results=[]
with tempfile.TemporaryDirectory(prefix="native-nested-",dir=G) as tmp:
 for lang in V["languages"]:
  scope=Path(tmp)/lang;scope.mkdir();gate=scope/"gate";subprocess.run([actor,"--init",gate],check=True)
  env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"scheduler"),SEMIO_LANGUAGE=lang,SEMIO_REPO_PROFILE="1")
  prefix=[str(cli),"--repo",str(W),"--lang="+lang];cmd=[*prefix,"capacity","run","--memory=64","--cpu=1","--",*prefix,"tools","exec","--light","python","--",str(Path(__file__).resolve()),"outer",str(cli),lang,str(W)]
  run=subprocess.run(cmd,cwd=scope,env=env,capture_output=True,text=True,timeout=120)
  assert run.returncode==7,(lang,run.returncode,run.stdout,run.stderr[-15000:]);result=json.loads(run.stdout);assert result["language"]==lang and not rows(gate) and not list((gate/"queue").glob("*.json"));results.append(result)
assert digests=={str(x):sha(x) for x in (cli,actor)}
print(json.dumps({"version":1,"subjects":digests,"results":results}))
