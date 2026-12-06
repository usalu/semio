"""🔬 Sample one owned full tree process at two bounded offsets."""
from pathlib import Path
import hashlib,json,os,signal,subprocess,sys,time
T=Path(__file__).parent; G=T/"🗑️generated"; binary=Path(sys.argv[1]).resolve(); sha=lambda:hashlib.sha256(binary.read_bytes()).hexdigest(); before=sha()
argv=[str(binary),"--lang=en","--json","tree","monorepo","qzxvjkqp"]; p=subprocess.Popen(argv,cwd=Path.cwd(),stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,start_new_session=True); started=time.monotonic(); data={"argv":argv,"pid":p.pid,"sha256":before,"samples":[]}
try:
 for offset in (25,65):
  delay=started+offset-time.monotonic()
  if delay>0: time.sleep(delay)
  if p.poll() is not None:
   data["samples"].append({"offset":offset,"state":"exited","exit":p.returncode}); break
  path=G/"routes"/f"tree-sample-late-{offset}.txt"; sample=subprocess.run(["/usr/bin/sample",str(p.pid),"5","5","-file",str(path)],capture_output=True,timeout=20)
  data["samples"].append({"offset":offset,"actualMs":round((time.monotonic()-started)*1000),"exit":sample.returncode,"stderr":sample.stderr.decode(errors="replace"),"path":str(path)})
finally:
 if p.poll() is None:
  os.killpg(p.pid,signal.SIGTERM)
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()
 data.update(childExit=p.returncode,elapsedMs=round((time.monotonic()-started)*1000),stable=sha()==before); (G/"routes/tree-sample-late.json").write_text(json.dumps(data,indent=2)); print(json.dumps(data))
