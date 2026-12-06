"""🎛️ Real public native capacity supervisor with isolated scheduler/ledger."""
from pathlib import Path
import hashlib,json,os,re,signal,subprocess,sys,tempfile,time
T=Path(__file__).resolve().parent;G=T/"🗑️generated";W=Path.cwd().resolve()
def wait(read,timeout=60):
 until=time.monotonic()+timeout
 while time.monotonic()<until:
  value=read()
  if value:return value
  time.sleep(.025)
 raise TimeoutError("owned supervisor evidence not observed")
if sys.argv[1]=="child":
 area=Path(os.environ["SEMIO_SUPERVISOR_PROOF"]);tag=sys.argv[2];desc=subprocess.Popen([sys.executable,"-c","import time;time.sleep(120)"]);info={"pid":os.getpid(),"descendant":desc.pid,"job":os.environ["SEMIO_SCHEDULED_JOB"],"grant":os.environ["SEMIO_HOST_CAPACITY_GRANT"],"recordDir":os.environ["SEMIO_RUN_DIRECTORY"],"runId":os.environ["SEMIO_RUN_ID"]};(area/(tag+".ready")).write_text(json.dumps(info));print("stream-out-"+tag,flush=True);print("stream-err-"+tag,file=sys.stderr,flush=True)
 try:wait(lambda:(area/(tag+".release")).exists(),90)
 finally:desc.terminate();desc.wait(timeout=5)
 sys.exit(7)
if sys.argv[1]!="verify" or len(sys.argv)!=5:raise SystemExit("verify-capacity-native-supervisor.py verify NEW OLD LEDGER_ACTOR")
new,old,actor=[Path(x).resolve(strict=True) for x in sys.argv[2:]];digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();subjects={str(x):digest(x) for x in (new,old,actor)};results=[]
with tempfile.TemporaryDirectory(prefix="native-supervisor-",dir=G) as tmp:
 base=Path(tmp).resolve()
 def scenario(name,cwd_choice,lang,cancel=False,mixed=False):
  scope=base/name;scope.mkdir();cwd=(scope/"cwd") if cwd_choice=="private" else W
  if cwd_choice=="private":cwd.mkdir()
  gate=scope/"gate";scheduler=scope/"scheduler";subprocess.run([actor,"--init",gate],check=True)
  env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_LANGUAGE=lang,SEMIO_REPO_PROFILE="1",SEMIO_SUPERVISOR_PROOF=str(scope));children=[]
  def start(binary,tag):
   prefix=[str(binary),*( ["--repo",str(W)] if cwd_choice=="private" else []),"--lang="+lang];cmd=[*prefix,"capacity","run","--memory=64","--cpu=1","--",*prefix,"tools","exec","--light","python","--",str(Path(__file__).resolve()),"child",tag];stdout=(scope/(tag+".stdout")).open("w+");stderr=(scope/(tag+".stderr")).open("w+");p=subprocess.Popen(cmd,cwd=cwd,env=env,stdout=stdout,stderr=stderr,text=True,start_new_session=(os.name!="nt"));children.append((p,stdout,stderr,tag));return p
  def text(file):file.flush();file.seek(0);return file.read()
  def events():
   p=scheduler/"log.ndjson";return [json.loads(x)["e"] for x in p.read_bytes().splitlines() if x.endswith(b"}")] if p.exists() else []
  try:
   main=start(new,"native");wait(lambda:(scope/"native.ready").exists());info=json.loads((scope/"native.ready").read_text());record=Path(info["recordDir"])/"run.json";before=json.loads(record.read_text());assert before["id"]==info["runId"] and before["state"]=="running" and before["pid"]==main.pid,before
   grant=gate/"grants"/(info["grant"]+".json");assert grant.is_file() and any(e["type"]=="submitted" and e["jobId"]==info["job"] for e in events())
   wait(lambda:"stream-out-native" in text(children[0][1]));wait(lambda:"stream-err-native" in text(children[0][2]));assert main.poll() is None
   peer=None
   if mixed:
    peer=start(old,"old");wait(lambda:(scope/"old.ready").exists());info2=json.loads((scope/"old.ready").read_text());assert info2["job"]!=info["job"] and (gate/"grants"/(info2["grant"]+".json")).is_file();wait(lambda:len([e for e in events() if e["type"]=="submitted"])==2)
   if cancel:
    if os.name=="nt":raise RuntimeError("Windows signal not qualified")
    main.send_signal(signal.SIGINT);assert main.wait(timeout=30)==130
    for pid in (info["pid"],info["descendant"]):
     try:os.kill(pid,0)
     except ProcessLookupError:continue
     raise AssertionError(("orphan remains",pid))
   else:(scope/"native.release").touch();assert main.wait(timeout=30)==7
   if peer:(scope/"old.release").touch();assert peer.wait(timeout=30)==7
   after=json.loads(record.read_text());assert after["id"]==before["id"] and after["pid"]==main.pid and after["state"]=="finished" and after["exitCode"]==main.returncode,after
   stderr=text(children[0][2]);blocks=[(int(m.group(1)),m.group(0)) for m in re.finditer(r"(?ms)^#repo-profile\tversion=1\tpid=(\d+)\tunit=ms\n.*?^#total[^\n]*",stderr)];own=[body for pid,body in blocks if pid==main.pid];assert any("capacity.native.supervisor" in body for body in own) and all("door.runtime" not in body for body in own) and any(pid!=main.pid and "capacity.native.scheduler" in body for pid,body in blocks),(name,stderr[-7000:]);assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
   ev=events();assert sum(e["type"]=="completed" for e in ev)==(2 if mixed else 1);results.append({"name":name,"cwd":cwd_choice,"language":lang,"exit":main.returncode,"streamed":True,"recordSettled":True,"mixed":mixed,"events":[e["type"] for e in ev]})
  finally:
   for p,out,err,tag in children:
    (scope/(tag+".release")).touch()
    if p.poll() is None:
     if os.name!="nt":os.killpg(p.pid,signal.SIGKILL)
     else:p.kill()
     p.wait(timeout=10)
    out.close();err.close()
 scenario("en-private","private","en");scenario("de-workspace","workspace","de");scenario("active-cancel","private","en",cancel=True);scenario("mixed","private","en",mixed=True)
assert subjects=={str(x):digest(x) for x in (new,old,actor)};print(json.dumps({"version":1,"subjects":subjects,"results":results}))
