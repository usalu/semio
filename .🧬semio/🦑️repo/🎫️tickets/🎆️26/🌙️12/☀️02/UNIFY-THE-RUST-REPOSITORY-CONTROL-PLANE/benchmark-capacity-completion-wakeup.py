"""⏱️ Paired public capacity runs on isolated ledgers with the same binary."""
from pathlib import Path
import hashlib,json,os,statistics,subprocess,sys,tempfile,time
T=Path(__file__).resolve().parent;G=T/"🗑️generated";W=Path.cwd().resolve()
if len(sys.argv)!=3:raise SystemExit("usage: benchmark-capacity-public.py FROZEN_REPO LEDGER_INITIALIZER")
cli,actor=[Path(x).resolve(strict=True) for x in sys.argv[1:]]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
before={str(p):sha(p) for p in (cli,actor)};results=[]
with tempfile.TemporaryDirectory(prefix="capacity-bench-",dir=G) as tmp:
 base=Path(tmp).resolve();cwd=base/"cwd";cwd.mkdir();stores={}
 for language in ("en","de"):
  for mode in ("native","retained"):
   gate=base/(language+"-"+mode+"-gate");scheduler=base/(language+"-"+mode+"-scheduler");stores[mode]=(gate,scheduler)
   if mode=="native":subprocess.run([str(actor),"--init",str(gate)],check=True,timeout=15)
  reference=None
  for n in range(4):
   for mode in (("native","retained") if n%2==0 else ("retained","native")):
    gate,scheduler=stores[mode]
    env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY")};env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_SCHEDULER_DIRECTORY=str(scheduler),SEMIO_LANGUAGE=language,SEMIO_REPO_PROFILE="1")
    cmd=[str(cli),"--repo",str(W),"--lang="+language,"capacity","run","--memory=64","--cpu=1","--",str(cli),"--repo",str(W),"--lang="+language,"--version"]
    start=time.monotonic_ns();run=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True,timeout=120);elapsed=(time.monotonic_ns()-start)/1e6
    assert run.returncode==0,(mode,language,run.returncode,run.stderr[-3000:]);assert run.stdout, (mode,language,run.stderr[-3000:])
    if reference is None:reference=run.stdout
    assert run.stdout==reference,(mode,language,run.stdout,reference)
    assert (gate/"ledger.version").exists()==(mode=="native") and not list((gate/"grants").glob("*.json"))
    phases=[]
    for line in run.stderr.decode(errors="replace").splitlines():
     fields=line.split("\t")
     if len(fields)>=7 and fields[0].isdigit():
      try: phases.append({"phase":fields[2],"durationMs":float(fields[4]),"selfMs":float(fields[5])})
      except ValueError:pass
    results.append({"language":language,"mode":mode,"round":n,"wallMs":round(elapsed,2),"profile":phases})
 assert before=={str(p):sha(p) for p in (cli,actor)}
summary=[]
for lang in ("en","de"):
 for mode in ("native","retained"):
  rows=[r for r in results if r["language"]==lang and r["mode"]==mode];warm=[r["wallMs"] for r in rows[1:]]
  summary.append({"language":lang,"mode":mode,"firstMs":rows[0]["wallMs"],"warmMedianMs":statistics.median(warm),"warmMinMs":min(warm),"warmMaxMs":max(warm),"warmN":len(warm)})
out={"version":1,"subjects":before,"summary":summary,"samples":results};path=G/"routes/capacity-completion-wakeup-benchmark.json";path.write_text(json.dumps(out,indent=2));print(json.dumps(summary))
