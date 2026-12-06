from pathlib import Path
import hashlib,json,os,subprocess,sys,tempfile
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd();cli=Path(sys.argv[1]).resolve();actor=Path(sys.argv[2]).resolve();cases=[("help",["--help"],False),("no-command",[],False),("bad-memory",["--memory=0"],True),("bad-cpu",["--cpu=no"],True),("bad-unit",["--unit=a"],True),("unknown",["--memory=64","--unknown-option"],True),("interactive",["--operation=interactive-service"],True)];cases=[("missing-memory-value",["--memory"],True),("missing-unit-value",["--unit"],True),("missing-cpu-value",["--cpu"],True)];out=[]
with tempfile.TemporaryDirectory(prefix="rejection-",dir=G) as tmp:
 for mode in ["physical","unmarked"]:
  for i,(name,flags,child) in enumerate(cases):
   scope=Path(tmp)/(mode+str(i));scope.mkdir();gate=scope/"g";scheduler=scope/"s";marker=scope/"ran";
   if mode=="physical":subprocess.run([actor,"--init",gate],check=True,capture_output=True,timeout=10)
   env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_AGENT_SESSION")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_REPO_PROFILE="1");language="en" if i%2==0 else "de";argv=[cli,"--repo",root,"--lang="+language,"capacity","run",*flags]
   if child:argv += ["--",sys.executable,"-c","from pathlib import Path;Path("+repr(str(marker))+").write_text(\"ran\")"]
   r=subprocess.run(argv,cwd=scope,env=env,capture_output=True,text=True,timeout=30);journal=scheduler/"log.ndjson";events=[json.loads(line)["e"]["type"] for line in journal.read_bytes().splitlines() if line.endswith(b"}")] if journal.exists() else [];errors=[x.strip() for x in r.stderr.splitlines() if x.startswith("error:")];out.append({"mode":mode,"case":name,"language":language,"exit":r.returncode,"ran":marker.exists(),"events":events,"error":errors[-1:] or r.stderr[:200],"door":"door.runtime" in r.stderr,"native":"capacity.native.supervisor" in r.stderr,"stdout":r.stdout[:180]})
print(json.dumps({"sha256":hashlib.sha256(cli.read_bytes()).hexdigest(),"cases":out}))
