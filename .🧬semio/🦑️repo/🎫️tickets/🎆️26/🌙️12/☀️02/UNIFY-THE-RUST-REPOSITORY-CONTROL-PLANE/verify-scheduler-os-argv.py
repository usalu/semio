from pathlib import Path
import hashlib,json,os,re,signal,subprocess,sys,tempfile,time
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd().resolve()
def wait(read,seconds=25):
 until=time.monotonic()+seconds
 while time.monotonic()<until:
  result=read()
  if result:return result
  time.sleep(.025)
 raise TimeoutError("expected public scheduler evidence did not appear")
if sys.argv[1]=="child":
 scope=Path(os.environ["SEMIO_ARGV_SCOPE"]);value=os.fsencode(sys.argv[2]).hex();row=json.dumps({"pid":os.getpid(),"hex":value,"job":os.environ["SEMIO_SCHEDULED_JOB"],"grant":os.environ["SEMIO_HOST_CAPACITY_GRANT"]})+"\n";fd=os.open(scope/"launches",os.O_CREAT|os.O_APPEND|os.O_WRONLY,0o600);os.write(fd,row.encode());os.close(fd);wait(lambda:(scope/"release").exists(),50);print("bytes="+value,flush=True);raise SystemExit(7)
cli=Path(sys.argv[1]).resolve();actor=Path(sys.argv[2]).resolve();sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();before=sha(cli);processes=[]
with tempfile.TemporaryDirectory(prefix="argv-proof-",dir=G) as tmp:
 scope=Path(tmp);cwd=scope/"cwd";cwd.mkdir();gate=scope/"gate";scheduler=scope/"scheduler";subprocess.run([actor,"--init",gate],check=True,capture_output=True,timeout=10)
 env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_AGENT_SESSION")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_ARGV_SCOPE=str(scope),SEMIO_REPO_PROFILE="1")
 prefix=[os.fsencode(str(x)) for x in [cli,"--repo",root,"--lang=en","capacity","run","--memory=64","--cpu=1","--",sys.executable,T/"verify-scheduler-os-argv.py","child"]]
 def events():
  p=scheduler/"log.ndjson";return [json.loads(x)["e"] for x in p.read_bytes().splitlines() if x.endswith(b"}")] if p.exists() else []
 def launches():
  p=scope/"launches";return [json.loads(x) for x in p.read_text().splitlines()] if p.exists() else []
 def start(value):
  proc=subprocess.Popen([*prefix,value],cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE);processes.append(proc);return proc
 try:
  for v in [b"\xff",b"\xfe","�".encode()]:
   start(v);row=wait(lambda:(launches()[-1] if launches() else None) if os.getenv("SEMIO_ARGV_RED")=="1" else next((x for x in launches() if x["hex"]==v.hex()),None));assert row["hex"]==v.hex(),("changed child argument",v.hex(),row)
  start(b"\xff");wait(lambda:next((x for x in events() if x["type"]=="attached"),None));before_rows=launches();assert len(before_rows)==3 and {x["hex"] for x in before_rows}=={"ff","fe","efbfbd"} and len({x["job"] for x in before_rows})==3
  (scope/"release").touch();outputs=[]
  for proc in processes:
   out,err=proc.communicate(timeout=40);txt=err.decode(errors="replace");head=f"#repo-profile\tversion=1\tpid={proc.pid}\tunit=ms";own=[x.split("#total",1)[0] for x in txt.split(head)[1:]];assert own and any("capacity.native.supervisor" in x for x in own) and all("door.runtime" not in x for x in own);assert "capacity.native.scheduler" in txt;outputs.append({"pid":proc.pid,"exit":proc.returncode,"stdout":out.decode(errors="replace")})
  rows=events();assert sum(e["type"]=="submitted" for e in rows)==3 and sum(e["type"]=="attached" for e in rows)==1 and sum(e["type"]=="completed" for e in rows)==3;assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"));assert [x["exit"] for x in outputs]==[7,7,7,1],outputs
  for row in before_rows:
   try:os.kill(row["pid"],0)
   except ProcessLookupError:continue
   raise AssertionError(("child not reaped",row))
  assert sha(cli)==before;print(json.dumps({"sha256":before,"launches":before_rows,"outputs":outputs,"eventTypes":[e["type"] for e in rows]}))
 finally:
  if sys.exc_info()[0] is not None:print(json.dumps({"launches":launches(),"events":[e["type"] for e in events()]}),file=sys.stderr)
  (scope/"release").touch()
  for proc in processes:
   if proc.poll() is None:proc.terminate()
  for proc in processes:
   try:out,err=proc.communicate(timeout=10)
   except subprocess.TimeoutExpired:proc.kill();out,err=proc.communicate()
   if sys.exc_info()[0] is not None:print(json.dumps({"pid":proc.pid,"exit":proc.returncode,"stderr":err.decode(errors="replace")[-1600:]}),file=sys.stderr)
