"""🎟️ Public capacity admission against isolated native and retained ledgers."""
from pathlib import Path
import hashlib,json,os,signal,subprocess,sys,tempfile,time
T=Path(__file__).resolve().parent;G=T/"🗑️generated";W=Path.cwd().resolve()
V=json.loads((T/"capacity-public-ledger-vectors.json").read_text())
TESTS=W/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests"
C=json.loads((TESTS/"public-run-vectors.json").read_text());ORACLE=TESTS/"public-run-oracle.py"
if len(sys.argv)!=3:raise SystemExit("usage: verify-capacity-public-ledger.py CANDIDATE LEDGER_INIT_ACTOR")
CLI,ACTOR=[Path(x).resolve(strict=True) for x in sys.argv[1:]]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def env_for(gate,scheduler,lang="en"):
 env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")}
 env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_LANGUAGE=lang);return env
def argv(lang,memory=64,cpu=1,tail=None):
 return [str(CLI),"--repo",str(W),"--lang="+lang,"capacity","run","--memory="+str(memory),"--cpu="+str(cpu),"--",str(CLI),"--repo",str(W),"--lang="+lang,"tools","exec","--light","python","--",str(ORACLE),*(C["argv"] if tail is None else tail)]
def snap(root):
 return {str(p.relative_to(root)):(p.read_bytes() if p.is_file() else None) for p in root.rglob("*") if not p.is_symlink()}
def init(root):
 out=subprocess.run([str(ACTOR),"--init",str(root)],capture_output=True,timeout=15);assert out.returncode==0,(out.returncode,out.stderr)
 assert (root/"ledger.version").is_file() and (root/"ledger.lock").is_file()
def clean(root):
 grants=root/"grants";assert not list(grants.glob("*.json")),list(grants.glob("*.json"))
def scheduler_observed(root):
 paths=[root/"state.json",root/"log.ndjson"]
 raw=b"\n".join(p.read_bytes() for p in paths if p.exists());assert b"capacity:explicit" in raw and b"capacity run" in raw,(paths,raw[-3000:]);return hashlib.sha256(raw).hexdigest()
def positive(base,mode,lang):
 scope=base/(mode+"-"+lang);scope.mkdir();gate=scope/"gate";sched=scope/"scheduler"
 if mode=="native":init(gate)
 run=subprocess.run(argv(lang),env={**env_for(gate,sched,lang),"SEMIO_REPO_PROFILE":"1"},cwd=scope,capture_output=True,timeout=120)
 assert run.returncode==V["expectedExit"],(mode,lang,run.returncode,run.stdout[-2000:],run.stderr[-2000:])
 rows=[json.loads(line) for line in run.stdout.decode().splitlines() if line.startswith("{")];assert len(rows)==1
 row=rows[0];assert run.stdout==(json.dumps(row,ensure_ascii=False)+"\n").encode("utf-8"),run.stdout;assert row["argv"]==C["argv"] and Path(row["cwd"]).resolve()==scope.resolve();grant=row["record"];assert row["grant"]==grant["id"] and grant["reservedMegabytes"]>=64 and grant["cpu"]>=1 and grant["retainReservation"] is True
 assert run.stderr.splitlines().count(C["stderr"].encode())==1;assert (grant.get("revision")==1)==(mode=="native"),(mode,grant);clean(gate)
 assert (gate/"ledger.version").exists()==(mode=="native") and (gate/"ledger.lock").exists()==(mode=="native")
 return {"mode":mode,"language":lang,"exit":run.returncode,"grant":row["grant"],"schedulerSha256":scheduler_observed(sched)}
def bad(base,kind):
 scope=base/kind;scope.mkdir();gate=scope/"gate";sched=scope/"scheduler"
 if kind=="mixed-legacy-lock":
  init(gate);lock=gate/"lock";lock.mkdir();(lock/"owner").write_text(str(os.getpid())+":"+str(int(time.time()*1000))+":abcdefgh")
 else:
  gate.mkdir()
  if kind in ("version-only","bad-version"):(gate/"ledger.version").write_bytes(b"incorrect\n" if kind=="bad-version" else b"repo-capacity-ledger-v1\n")
  if kind=="lock-only":(gate/"ledger.lock").write_bytes(b"0")
 before=snap(gate);run=subprocess.run(argv("en"),env=env_for(gate,sched),cwd=scope,capture_output=True,timeout=120)
 assert run.returncode not in (0,7) and C["stderr"].encode() not in run.stderr,(kind,run.returncode,run.stderr[-3000:]);after=snap(gate)
 assert all(k in after and after[k]==v for k,v in before.items()),(kind,before,after)
 assert not list((gate/"grants").glob("*.json")),kind
 return {"case":kind,"exit":run.returncode,"preserved":True}
def queued(base):
 if os.name=="nt":return {"case":"queued-cancel","skipped":"Windows console signal semantics require a dedicated fixture"}
 scope=base/"queue-test";scope.mkdir();gate=scope/"gate";sched=scope/"scheduler";init(gate);ready=scope/"ready.json";env=env_for(gate,sched)
 holder=subprocess.Popen(argv("en",cpu=os.cpu_count(),tail=[]),cwd=scope,env={**env,"SEMIO_CAPACITY_PROOF_READY":str(ready)},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,start_new_session=True);waiter=None
 try:
  deadline=time.monotonic()+90
  while not ready.exists() and holder.poll() is None and time.monotonic()<deadline:time.sleep(.05)
  assert ready.exists(),("holder not ready",holder.poll());row=json.loads(ready.read_text());grant=gate/"grants"/(row["grant"]+".json");assert grant.is_file()
  waiter_ready=scope/"waiter.json";waiter=subprocess.Popen(argv("en"),cwd=scope,env={**env,"SEMIO_CAPACITY_PROOF_READY":str(waiter_ready)},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
  deadline=time.monotonic()+60;queue=gate/"queue"
  while time.monotonic()<deadline and waiter.poll() is None and not list(queue.glob("*.json")):time.sleep(.05)
  rows=list(queue.glob("*.json"));assert rows and waiter.poll() is None,("no waiter",waiter.poll());assert json.loads(rows[0].read_text())["request"]["minimumMegabytes"]==64
  waiter.send_signal(signal.SIGINT);assert waiter.wait(timeout=20)==130;assert not waiter_ready.exists() and not list(queue.glob("*.json")) and grant.is_file()
  holder.send_signal(signal.SIGINT);assert holder.wait(timeout=20)==130
  for pid in (row["pid"],row["descendant"]):
   try:os.kill(pid,0)
   except ProcessLookupError:continue
   raise AssertionError(("owned child remains",pid))
  clean(gate);return {"case":"queued-cancel","observedWaiter":True,"exit":130,"retired":True,"schedulerSha256":scheduler_observed(sched)}
 finally:
  for process in (waiter,holder):
   if process and process.poll() is None:
    if process is holder:os.killpg(process.pid,signal.SIGKILL)
    else:process.kill()
    process.wait(timeout=10)
before={str(x):sha(x) for x in (CLI,ACTOR)};results=[]
with tempfile.TemporaryDirectory(prefix="cap-public-ledger-",dir=G) as tmp:
 base=Path(tmp).resolve()
 modes=("retained",) if os.environ.get("SEMIO_PROOF_RETAINED_ONLY")=="1" else ("native","retained")
 for mode in modes:
  for lang in V["languages"]:results.append(positive(base,mode,lang))
 if modes!=("retained",):
  for kind in V["invalidMarkers"]:results.append(bad(base,kind))
  results.append(queued(base))
assert before=={str(x):sha(x) for x in (CLI,ACTOR)}
print(json.dumps({"version":1,"subjects":before,"results":results},ensure_ascii=False))
