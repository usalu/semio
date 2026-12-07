from pathlib import Path
import hashlib,json,os,signal,subprocess,sys,time
ticket=Path(sys.argv[1]).resolve(); routes=ticket/"🗑️generated/routes"
candidate=json.loads((routes/"search-parallel-subject.json").read_text())
actor=Path(candidate["binary"])
assert hashlib.file_digest(actor.open("rb"),"sha256").hexdigest()==candidate["sha256"]
started=time.monotonic()
run=subprocess.Popen([actor,"--lang=en","--json","search","codex-needle-6931"],stdout=subprocess.PIPE,stderr=subprocess.PIPE,env={**os.environ,"SEMIO_REPO_PROFILE":"json"})
try:
 time.sleep(2)
 assert run.poll() is None,"search finished before the cancellation test"
 elapsed=time.monotonic()
 run.send_signal(signal.SIGINT)
 output,error=run.communicate(timeout=10)
 latency=(time.monotonic()-elapsed)*1000
 assert run.returncode in (-signal.SIGINT,130),(run.returncode,error[:1000])
 assert not output, output[:1000]
 receipt={"binary":str(actor),"sha256":candidate["sha256"],"exit":run.returncode,"signalAfterMilliseconds":(elapsed-started)*1000,"cancellationMilliseconds":latency,"stdoutBytes":len(output),"stderrBytes":len(error)}
 (routes/"search-inventory-public-cancel.json").write_text(json.dumps(receipt,indent=2))
 print(receipt)
finally:
 if run.poll() is None:
  run.kill()
  run.communicate()
