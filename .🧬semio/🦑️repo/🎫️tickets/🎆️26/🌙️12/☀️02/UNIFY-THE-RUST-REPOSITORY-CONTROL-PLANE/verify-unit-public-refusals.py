from pathlib import Path
import hashlib,json,os,subprocess,sys,tempfile
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd();cli=Path(sys.argv[1]).resolve();actor=Path(sys.argv[2]).resolve();cases=[("missing-fields",["--unit=bad"]),("bad-kind",["--unit=a|host|nonsense"]),("empty-crate",["--unit=|host|library"]),("extra-field",["--unit=a|host|library|extra"]),("bad-memory",["--unit=a|host|library","--memory=abc"]),("interactive-needs-memory",["--unit=a|host|library","--operation=interactive-service"])];results=[]
with tempfile.TemporaryDirectory(prefix="unit-errors-",dir=G) as tmp:
 for mode in ["native","retained"]:
  for i,(name,flags) in enumerate(cases):
   scope=Path(tmp)/(mode+str(i));scope.mkdir();gate=scope/"g";scheduler=scope/"s";marker=scope/"ran";
   if mode=="native":subprocess.run([actor,"--init",gate],check=True,capture_output=True,timeout=10)
   env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_AGENT_SESSION")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_REPO_PROFILE="1");language="en" if i%2==0 else "de";run=subprocess.run([cli,"--repo",root,"--lang="+language,"capacity","run",*flags,"--",sys.executable,"-c","from pathlib import Path;Path("+repr(str(marker))+").write_text(\"ran\")"],cwd=scope,env=env,capture_output=True,text=True,timeout=45);assert run.returncode!=0 and not marker.exists(),(mode,name,run.returncode);results.append({"mode":mode,"name":name,"language":language,"exit":run.returncode,"stderr":run.stderr[-1800:],"native":"capacity.native.supervisor" in run.stderr,"retained":"door.runtime" in run.stderr})
print(json.dumps({"sha256":hashlib.sha256(cli.read_bytes()).hexdigest(),"results":results}))
