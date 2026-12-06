"""🔬 Observe public Go tool admission on isolated physical stores."""
import hashlib,json,os,subprocess,tempfile,time
from pathlib import Path
ticket=Path(__file__).resolve().parent; generated=ticket/"🗑️generated"; root=next(p for p in ticket.parents if (p/"Cargo.toml").exists()); cli=generated/"cs/unit-proof-87c3c7736f47/repo"; actor=generated/"capacity-lock-actor"
results=[]
for marked in (False,True):
 with tempfile.TemporaryDirectory(dir=generated,prefix="tools-go-") as tmp:
  scope=Path(tmp); gate=scope/"gate"
  if marked: subprocess.run([actor,"--init",gate],check=True,capture_output=True,timeout=10)
  else: gate.mkdir()
  env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB","SEMIO_TOOL_REPO","SEMIO_REPO_BINARY")}
  env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate),SEMIO_REPO_PROFILE="1",SEMIO_LANGUAGE="en")
  cmd=[str(cli),"--repo",str(root),"--lang=en","tools","exec","go","--","version"]
  start=time.monotonic()
  try:
   proc=subprocess.run(cmd,cwd=root,env=env,capture_output=True,text=True,timeout=50); code=proc.returncode; out=proc.stdout; err=proc.stderr
  except subprocess.TimeoutExpired as e: code=None; out=(e.stdout or b"").decode(errors="replace") if isinstance(e.stdout,bytes) else e.stdout or ""; err=(e.stderr or b"").decode(errors="replace") if isinstance(e.stderr,bytes) else e.stderr or ""
  files=[str(p.relative_to(gate)) for p in gate.rglob("*") if p.is_file()]
  results.append(dict(marked=marked,status=code,seconds=round(time.monotonic()-start,3),stdout=out,stderr=err,files=files))
receipt=dict(binary=str(cli),sha256=hashlib.sha256(cli.read_bytes()).hexdigest(),argv=["--repo",str(root),"--lang=en","tools","exec","go","--","version"],cases=results)
(generated/"routes/tools-admitted-go-baseline.json").write_text(json.dumps(receipt,indent=2,ensure_ascii=False))
print(json.dumps(receipt,ensure_ascii=False))
