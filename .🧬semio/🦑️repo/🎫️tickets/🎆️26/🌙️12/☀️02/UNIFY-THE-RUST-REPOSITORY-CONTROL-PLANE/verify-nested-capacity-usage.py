from pathlib import Path
import hashlib,json,os,re,subprocess,sys,tempfile
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd().resolve()
def grants(g):return [json.loads(p.read_bytes()) for p in (g/"grants").glob("*.json")]
def events(s):
 p=s/"log.ndjson";return [json.loads(x)["e"] for x in p.read_bytes().splitlines() if x.endswith(b"}")] if p.exists() else []
if sys.argv[1]=="outer":
 cli,lang,mode,source=sys.argv[2:6];root=Path(source);gate=Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"]);scheduler=Path(os.environ["SEMIO_SCHEDULER_DIRECTORY"]);held=os.environ["SEMIO_HOST_CAPACITY_GRANT"];scope=Path.cwd();messages=json.loads((root/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧬️schema/🔣️.json").read_bytes())["definitions"]["RunFaultMessages"]["const"];prefix=[cli,"--repo",str(root),"--lang="+lang];results=[]
 cases=[("memory",["--memory=0"],"positive","--memory",True),("cpu",["--cpu=no"],"positive","--cpu",True),("unit",["--unit=bad"],"unit","",True),("unknown-operation",["--operation=not-an-operation"],"operation","not-an-operation",True),("empty-boundary",[],"command","",False),("help",["--help"],None,"",False)]
 for name,flags,key,value,child in cases:
  marker=scope/(name+".child");argv=[*prefix,"capacity","run",*flags]
  if child:argv += ["--",sys.executable,"-c","from pathlib import Path;Path("+repr(str(marker))+").write_text(\"ran\")"]
  elif name=="empty-boundary":argv += ["--"]
  proc=subprocess.Popen(argv,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True);stdout,stderr=proc.communicate(timeout=30);expected=None if key is None else messages[key][lang].replace("{value}",value);head=f"#repo-profile\tversion=1\tpid={proc.pid}\tunit=ms";own=[x.split("#total",1)[0] for x in stderr.split(head)[1:]];native=any("capacity.native.usage" in x for x in own);door=any("door.runtime" in x for x in own);listed=[x for x in events(scheduler) if x["type"]=="submitted"];active=grants(gate);assert not marker.exists() and len(active)==1 and active[0]["id"]==held and not list((gate/"queue").glob("*.json")),(name,active,stderr[-2000:]);assert len(listed)==1,(name,listed);assert proc.returncode==(0 if name=="help" else 1),(name,proc.returncode,stderr[-3000:]);localized=expected is None or expected in stderr
  if mode=="native" and name!="help":assert localized and native and not door,(name,stderr[-3000:])
  if name=="help":assert stdout and not door
  results.append({"case":name,"exit":proc.returncode,"nativeUsage":native,"door":door,"localized":localized,"stderr":stderr[-2000:]})
 print(json.dumps({"language":lang,"heldGrant":held,"results":results}),flush=True);raise SystemExit(7)
mode=sys.argv[1];cli=Path(sys.argv[2]).resolve();actor=Path(sys.argv[3]).resolve();before=hashlib.sha256(cli.read_bytes()).hexdigest();results=[]
with tempfile.TemporaryDirectory(prefix="nested-usage-",dir=G) as tmp:
 for lang in ("en","de"):
  scope=Path(tmp)/lang;scope.mkdir();gate=scope/"g";scheduler=scope/"s";subprocess.run([actor,"--init",gate],check=True,capture_output=True,timeout=10);env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_REPO_PROFILE="1");prefix=[str(cli),"--repo",str(root),"--lang="+lang];r=subprocess.run([*prefix,"capacity","run","--memory=64","--cpu=1","--",*prefix,"tools","exec","--light","python","--",str(T/"verify-nested-capacity-usage.py"),"outer",str(cli),lang,mode,str(root)],cwd=scope,env=env,capture_output=True,text=True,timeout=90);assert r.returncode==7,(lang,r.returncode,r.stdout[-2000:],r.stderr[-5000:]);results.append(json.loads(r.stdout));assert not grants(gate) and not list((gate/"queue").glob("*.json"));rows=events(scheduler);assert sum(e["type"]=="submitted" for e in rows)==1 and sum(e["type"]=="completed" for e in rows)==1,rows
assert before==hashlib.sha256(cli.read_bytes()).hexdigest();print(json.dumps({"sha256":before,"mode":mode,"results":results}))
