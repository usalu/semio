"""🧪 Exercise public registered Go admission and child custody."""
import hashlib,json,os,signal,subprocess,sys,tempfile,time
from pathlib import Path
T=Path(__file__).resolve().parent; G=T/"🗑️generated"; root=next(p for p in T.parents if (p/"Cargo.toml").exists()); cli=Path(sys.argv[1]).resolve(); actor=(G/"capacity-lock-actor").resolve(); expected=sys.argv[2] if len(sys.argv)>2 else "reference"
base={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")}
base.update(SEMIO_REPO_PROFILE="1", VSCODE_INJECTION="drop-me", GO_PROOF_TOKEN="visible")
rows=[]
def call(env,language,tail,timeout=45):
 cmd=[str(cli),"--repo",str(root),"--lang="+language,"tools","exec","go","--",*tail]
 return subprocess.run(cmd,cwd=root,env=env,capture_output=True,timeout=timeout)
with tempfile.TemporaryDirectory(prefix="tool-gate-",dir=G) as d:
 scope=Path(d); tool=scope/"go"
 tool.write_text("#!"+sys.executable+"\n"+"""import json,os,sys,time,subprocess
from pathlib import Path
args=sys.argv[1:]
if len(args)>1 and args[1]=="wait":
 child=subprocess.Popen([sys.executable,"-c","import time; time.sleep(120)"])
 Path(os.environ["GO_PROOF_MARKER"]).write_text(str(os.getpid())+","+str(child.pid))
 while True: time.sleep(1)
print(json.dumps(dict(arguments=args,cwd=os.getcwd(),language=os.getenv("SEMIO_LANGUAGE"),filtered="VSCODE_INJECTION" not in os.environ,token=os.getenv("GO_PROOF_TOKEN"),grant=bool(os.getenv("SEMIO_HOST_CAPACITY_GRANT")),job=bool(os.getenv("SEMIO_SCHEDULED_JOB"))),ensure_ascii=False))
print("owned-child-stderr",file=sys.stderr)
sys.exit(7)
"""); tool.chmod(0o700)
 for marked in (False,True):
  for language in ("en","de"):
   gate=scope/(str(marked)+language);
   if marked: subprocess.run([actor,"--init",gate],check=True,capture_output=True)
   else: gate.mkdir()
   env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_TOOL_GO=str(tool)); realenv=dict(env); realenv.pop("SEMIO_TOOL_GO"); real=call(realenv,language,["version"]);
   if not marked or expected=="candidate": assert real.returncode==0 and real.stdout.startswith(b"go version go"),(real.returncode,real.stderr)
   else: assert real.returncode!=0 and not real.stdout
   rows.append(dict(marked=marked,language=language,realGo=real.returncode,stdout=real.stdout.decode(errors="replace"),stderr=real.stderr.decode(errors="replace"))); a=call(env,language,["version","two words","","Grüße"]); text=a.stderr.decode(errors="replace")
   if not marked or expected=="candidate":
    assert a.returncode==7,(a.returncode,text); child=json.loads(a.stdout); assert child["arguments"]==["version","two words","","Grüße"] and child["filtered"] and child["token"]=="visible" and child["grant"] and not child["job"] and child["language"]==language,child
    assert "owned-child-stderr" in text
   else: assert a.returncode!=0 and not a.stdout and "physical writer" in text,(a.returncode,text)
   rows.append(dict(marked=marked,language=language,status=a.returncode,stdout=a.stdout.decode(errors="replace"),stderr=text,files=[str(x.relative_to(gate)) for x in gate.rglob("*") if x.is_file()]))
   if marked:
    foreign=dict(env,SEMIO_HOST_CAPACITY_GRANT="foreign_grant"); denied=call(foreign,language,["version","foreign"]); assert denied.returncode!=7 and not denied.stdout,(denied.returncode,denied.stdout,denied.stderr); rows.append(dict(marked=True,language=language,foreign=denied.returncode,stderr=denied.stderr.decode(errors="replace")))
   if not marked or expected=="candidate":
    for signal_mode in ("process","group"):
     marker=scope/("birth-"+str(marked)+language+signal_mode);env["GO_PROOF_MARKER"]=str(marker)
     process=subprocess.Popen([str(cli),"--repo",str(root),"--lang="+language,"tools","exec","go","--","version","wait"],cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
     try:
      until=time.monotonic()+35
      while not marker.exists() and process.poll() is None and time.monotonic()<until:time.sleep(.03)
      assert marker.exists(),process.communicate(timeout=3); pids=[int(x) for x in marker.read_text().split(",")]; os.kill(process.pid if signal_mode=="process" else -process.pid,signal.SIGINT);out,err=process.communicate(timeout=15)
      assert process.returncode==(130 if marked and expected=="candidate" else 1),(process.returncode,err.decode(errors="replace"))
      for pid in pids:
       try:os.kill(pid,0)
       except ProcessLookupError:pass
       else:raise AssertionError(f"child {pid} not reaped")
      grants=gate/"grants"; assert not grants.exists() or not list(grants.glob("*.json")),list(grants.glob("*.json"))
      rows.append(dict(marked=marked,language=language,cancel=process.returncode,signalMode=signal_mode,stderr=err.decode(errors="replace"),childReaped=True))
     finally:
      if process.poll() is None:process.kill();process.wait()
 (G/("routes/tools-admitted-direct-"+expected+".json")).write_text(json.dumps(dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),cases=rows),ensure_ascii=False,indent=2))
 for language in ("en","de"):
  gate=scope/("parent-"+language);subprocess.run([actor,"--init",gate],check=True,capture_output=True)
  env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/("scheduler-"+language)),SEMIO_TOOL_GO=str(tool))
  outer=[str(cli),"--repo",str(root),"--lang="+language,"capacity","run","--memory=768","--cpu=1","--",str(cli),*(["--repo",str(root)] if os.environ.get("SEMIO_PROOF_CHILD_REPO")=="1" else []),"--lang="+language,"tools","exec","go","--","version","parent"]
  parent=subprocess.run(outer,cwd=root,env=env,capture_output=True,timeout=60)
  (G/("routes/tools-admitted-nested-"+expected+"-"+language+".json")).write_text(json.dumps(dict(argv=outer,status=parent.returncode,stdout=parent.stdout.decode(errors="replace"),stderr=parent.stderr.decode(errors="replace")),ensure_ascii=False,indent=2))
  if expected=="candidate":
   assert parent.returncode==7,(parent.returncode,parent.stderr); item=json.loads(parent.stdout);assert item["grant"] and item["job"] and item["arguments"]==["version","parent"],item
  else: assert parent.returncode!=7 and not parent.stdout,(parent.returncode,parent.stdout,parent.stderr)
  assert not (gate/"grants").exists() or not list((gate/"grants").glob("*.json"))
  rows.append(dict(language=language,ownedParent=parent.returncode,stdout=parent.stdout.decode(errors="replace"),stderr=parent.stderr.decode(errors="replace")))
 gate=scope/"sibling-gate";subprocess.run([actor,"--init",gate],check=True,capture_output=True)
 marker=scope/"sibling-parent"; helper=scope/"parent.py"
 helper.write_text("import json,os,time,pathlib\npathlib.Path(os.environ[\"PROOF_PARENT_MARKER\"]).write_text(json.dumps({k:v for k,v in os.environ.items() if k in (\"SEMIO_HOST_CAPACITY_GRANT\",\"SEMIO_HOST_CAPACITY_PLAN\",\"SEMIO_SCHEDULED_JOB\")}))\ntime.sleep(90)\n")
 env=dict(base,SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scope/"sibling-scheduler"),SEMIO_TOOL_GO=str(tool),PROOF_PARENT_MARKER=str(marker))
 outer=[str(cli),"--repo",str(root),"--lang=en","capacity","run","--memory=768","--cpu=1","--",sys.executable,str(helper)]
 parent=subprocess.Popen(outer,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,start_new_session=True)
 try:
  until=time.monotonic()+40
  while not marker.exists() and parent.poll() is None and time.monotonic()<until:time.sleep(.03)
  assert marker.exists(),parent.communicate(timeout=3); inherited=json.loads(marker.read_text());assert inherited.get("SEMIO_HOST_CAPACITY_GRANT") and inherited.get("SEMIO_SCHEDULED_JOB"),list(inherited)
  foreign=dict(env,**inherited); sibling=call(foreign,"en",["version","sibling"]); assert sibling.returncode!=7 and not sibling.stdout,(sibling.returncode,sibling.stdout,sibling.stderr)
  rows.append(dict(sibling=sibling.returncode,stderr=sibling.stderr.decode(errors="replace"),borrowedFields=sorted(inherited)))
 finally:
  if parent.poll() is None:os.killpg(parent.pid,signal.SIGINT)
  try:parent.communicate(timeout=15)
  except subprocess.TimeoutExpired:parent.kill();parent.communicate()
 assert not (gate/"grants").exists() or not list((gate/"grants").glob("*.json"))
 receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),cases=rows); (G/("routes/tools-admitted-public-"+expected+("-repo" if os.environ.get("SEMIO_PROOF_CHILD_REPO")=="1" else "")+".json")).write_text(json.dumps(receipt,indent=2,ensure_ascii=False)); print(json.dumps(receipt,ensure_ascii=False))
