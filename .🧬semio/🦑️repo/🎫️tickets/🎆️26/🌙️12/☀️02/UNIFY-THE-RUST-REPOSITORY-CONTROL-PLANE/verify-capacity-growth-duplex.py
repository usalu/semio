"""🪢 Exercise a physical supplemental lease with and without a genuine parent."""
import hashlib,json,os,queue,signal,subprocess,sys,tempfile,threading,time,uuid
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists())
if sys.argv[1]=="child":
 cli=Path(sys.argv[2]);gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"]);parent=os.environ.get("SEMIO_HOST_CAPACITY_GRANT");reports=[]
 request=uuid.uuid4().hex;cmd=[str(cli),"--hold-capacity-growth-v1",request,"128","0"];p=subprocess.Popen(cmd,cwd=root,env=os.environ,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE);result=queue.Queue();thread=threading.Thread(target=lambda:result.put(p.stdout.readline()),daemon=True);thread.start()
 try:
  line=result.get(timeout=30);assert line,(p.poll(),p.stderr.read() if p.poll() is not None else b"");reply=json.loads(line);assert reply=={"id":request,"megabytes":128},reply
  files=list((gate/"grants").glob("*.json"));grants=[json.loads(path.read_text()) for path in files];selected=[row for row in grants if row["id"]==request];assert len(selected)==1 and selected[0]["pid"]==p.pid and selected[0]["operation"]=="cargo-growth" and selected[0]["reservedMegabytes"]==128,(reply,grants);assert any(row["id"]==parent for row in grants)==bool(parent),(parent,grants);assert len(grants)==(2 if parent else 1),grants
  p.stdin.close();code=p.wait(timeout=15);assert code==0,code;assert not (gate/"grants"/(request+".json")).exists();assert not p.stdout.read();reports.append(dict(status=code,grant=selected[0],parentPresent=bool(parent)))
 finally:
  if p.poll() is None:p.kill();p.wait()
 assert not list((gate/"queue").glob("*.json")),list((gate/"queue").glob("*.json"))
 print(json.dumps(dict(parent=bool(parent),cases=reports),ensure_ascii=False));sys.exit(0)
cli=Path(sys.argv[1]).resolve();actor=G/"capacity-lock-actor";rows=[]
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")};base["SEMIO_REPO_PROFILE"]="1"
with tempfile.TemporaryDirectory(prefix="growth-duplex-",dir=G) as d:
 scope=Path(d)
 for nested in (False,True):
  gate=scope/("nested" if nested else "root");subprocess.run([actor,"--init",gate],capture_output=True,check=True);scheduler=scope/(gate.name+"-scheduler");env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_TOOL_REPO=str(cli),SEMIO_WORKSPACE_ROOT=str(root));inner=[sys.executable,__file__,"child",str(cli)];cmd=([str(cli),"--repo",str(root),"--lang=en","capacity","run","--memory=768","--cpu=1","--"] if nested else [])+inner;r=subprocess.run(cmd,cwd=root,env=env,capture_output=True,timeout=70);assert r.returncode==0,(nested,r.returncode,r.stdout,r.stderr[-6000:]);result=json.loads(r.stdout);assert result["parent"]==nested and all(not row for row in (list((gate/"queue").glob("*.json")),list((gate/"grants").glob("*.json"))));log=scheduler/"log.ndjson";events=[json.loads(line)["e"] for line in log.read_text().splitlines()] if log.exists() else [];submitted=[event for event in events if event["type"]=="submitted"];assert len(submitted)==(1 if nested else 0),events;rows.append(dict(nested=nested,result=result,submissions=len(submitted),stderr=r.stderr.decode(errors="replace")))
 gate=scope/"queued";subprocess.run([actor,"--init",gate],capture_output=True,check=True)
 env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES="2048",SEMIO_HOST_CAPACITY_CORES="2",SEMIO_TOOL_REPO=str(cli),SEMIO_WORKSPACE_ROOT=str(root))
 request=uuid.uuid4().hex;p=subprocess.Popen([str(cli),"--hold-capacity-growth-v1",request,"128","0"],cwd=root,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 try:
  deadline=time.monotonic()+15;queued=None
  while time.monotonic()<deadline and p.poll() is None:
   for path in (gate/"queue").glob("*.json"):
    row=json.loads(path.read_text())
    if row.get("request",{}).get("id")==request:queued=row;break
   if queued:break
   time.sleep(.02)
  assert queued is not None,(p.poll(),"request never observed in queue")
  p.stdin.close();p.stdin=None;out,err=p.communicate(timeout=15)
  assert p.returncode==130 and not out,(p.returncode,out,err)
  assert not list((gate/"queue").glob("*.json")) and not list((gate/"grants").glob("*.json"))
  rows.append(dict(queuedEof=True,queue=queued,status=p.returncode,stderr=err.decode(errors="replace")))
 finally:
  if p.poll() is None:p.kill();p.communicate()
 gate=scope/"forged";subprocess.run([actor,"--init",gate],capture_output=True,check=True)
 env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_TOOL_REPO=str(cli),SEMIO_WORKSPACE_ROOT=str(root))
 owner_id=uuid.uuid4().hex;owner=subprocess.Popen([str(cli),"--hold-capacity-growth-v1",owner_id,"128","0"],cwd=root,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 try:
  result=queue.Queue();threading.Thread(target=lambda:result.put(owner.stdout.readline()),daemon=True).start();line=result.get(timeout=30);assert json.loads(line)=={"id":owner_id,"megabytes":128},line
  forged_id=uuid.uuid4().hex;forged_env=dict(env,SEMIO_HOST_CAPACITY_GRANT=owner_id);attempt=subprocess.Popen([str(cli),"--hold-capacity-growth-v1",forged_id,"128","0"],cwd=root,env=forged_env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE);attempt.wait(timeout=15);attempt.stdout_value=attempt.stdout.read();attempt.stderr_value=attempt.stderr.read();attempt.stdin.close()
  assert attempt.returncode!=0 and not attempt.stdout_value,(attempt.returncode,attempt.stdout_value,attempt.stderr_value)
  assert not (gate/"grants"/(forged_id+".json")).exists() and not list((gate/"queue").glob("*.json"))
  assert (gate/"grants"/(owner_id+".json")).exists()
  owner.stdin.close();owner.stdin=None;out,err=owner.communicate(timeout=15);assert owner.returncode==0 and not out,(owner.returncode,out,err)
  assert not list((gate/"grants").glob("*.json"))
  rows.append(dict(forgedSibling=True,status=attempt.returncode,stderr=attempt.stderr_value.decode(errors="replace")))
 finally:
  if owner.poll() is None:owner.kill();owner.communicate()

 gate=scope/"stop";subprocess.run([actor,"--init",gate],capture_output=True,check=True)
 env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_TOOL_REPO=str(cli),SEMIO_WORKSPACE_ROOT=str(root))
 request=uuid.uuid4().hex;worker=subprocess.Popen([str(cli),"--hold-capacity-growth-v1",request,"128","0"],cwd=root,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 try:
  lines=queue.Queue()
  def read_stop():
   while line:=worker.stdout.readline():lines.put(line)
  threading.Thread(target=read_stop,daemon=True).start()
  assert json.loads(lines.get(timeout=30))=={"id":request,"megabytes":128}
  path=gate/"grants"/(request+".json");assert path.exists()
  worker.send_signal(signal.SIGINT)
  try:line=lines.get(timeout=8)
  except queue.Empty:raise AssertionError(("no stop notification",worker.poll(),path.exists()))
  assert json.loads(line)=={"id":request,"stop":"interrupted"},line
  time.sleep(.25);assert worker.poll() is None and path.exists(),("grant released before acknowledgement",worker.poll())
  worker.stdin.close();worker.stdin=None;out,err=worker.communicate(timeout=15)
  assert worker.returncode in (0,130) and not out,(worker.returncode,out,err)
  assert not list((gate/"grants").glob("*.json")) and not list((gate/"queue").glob("*.json"))
  rows.append(dict(interrupted=True,heldUntilEof=True,status=worker.returncode))
 finally:
  if worker.poll() is None:worker.kill();worker.communicate()

receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),cases=rows);(G/("routes/capacity-growth-duplex-"+cli.parent.name+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False));print(json.dumps(receipt,ensure_ascii=False))
