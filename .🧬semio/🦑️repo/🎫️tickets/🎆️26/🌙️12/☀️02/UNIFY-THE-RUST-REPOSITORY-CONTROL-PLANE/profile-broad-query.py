from pathlib import Path
import hashlib,json,os,signal,subprocess,sys,time
t=Path(sys.argv[1]).resolve(); routes=t/"🗑️generated/routes"
receipt=json.loads((routes/"search-ticket-days-subject.json").read_text())
actor=Path(receipt["binary"])
assert hashlib.file_digest(actor.open("rb"),"sha256").hexdigest()==receipt["sha256"]
started=time.monotonic()
run=subprocess.Popen([actor,"--lang=en","query","codex-needle-6931"],stdout=subprocess.PIPE,stderr=subprocess.PIPE,env={**os.environ,"SEMIO_REPO_PROFILE":"json"})
try:
 for at in (5,15,25,35,45,55,65,75,85,95):
  time.sleep(max(0,at-(time.monotonic()-started)))
  if run.poll() is not None: break
  target=routes/f"broad-query-sample-{at:02}.txt"
  subprocess.run(["/usr/bin/sample",str(run.pid),"1","-file",str(target)],capture_output=True,timeout=8,check=False)
 out,err=run.communicate(timeout=180)
 assert run.returncode==0
 (routes/"broad-query-profile-baseline.json").write_text(json.dumps({"actor":receipt["sha256"],"durationSeconds":time.monotonic()-started,"stdoutDigest":hashlib.sha256(out).hexdigest(),"stderr":err.decode("utf-8","replace")},indent=2))
finally:
 if run.poll() is None: run.send_signal(signal.SIGINT); run.communicate()
