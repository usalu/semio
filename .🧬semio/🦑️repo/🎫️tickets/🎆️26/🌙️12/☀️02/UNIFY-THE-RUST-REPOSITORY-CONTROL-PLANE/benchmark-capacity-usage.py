"""⏱️ Measure matched warm public argument failures with scheduler and gate storage isolated."""
from pathlib import Path
import hashlib,json,os,statistics,subprocess,sys,tempfile,time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path.cwd()
binary = Path(sys.argv[1]).resolve(strict=True)
sha = hashlib.sha256(binary.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(dir=generated) as temp:
    scope=Path(temp)
    env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_REPO_PROFILE","SEMIO_AGENT_SESSION")}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(scope/"gate"),SEMIO_SCHEDULER_DIRECTORY=str(scope/"scheduler"))
    args=[binary,"--repo",root,"--lang=en","capacity","run","--memory=0","--",sys.executable,"-c","raise SystemExit(88)"]
    samples=[]
    for i in range(8):
        start=time.monotonic_ns()
        run=subprocess.run(args,cwd=scope,env=env,capture_output=True,timeout=30)
        elapsed=(time.monotonic_ns()-start)/1000000
        assert run.returncode==1 and b"requires a positive integer" in run.stderr and not run.stdout
        if i: samples.append(round(elapsed,2))
assert hashlib.sha256(binary.read_bytes()).hexdigest()==sha
result={"sha256":sha,"warmSamplesMs":samples,"medianMs":statistics.median(samples)}
(generated/"routes"/("usage-latency-"+sha[:12]+".json")).write_text(json.dumps(result,indent=2)+"\n")
print(result)
