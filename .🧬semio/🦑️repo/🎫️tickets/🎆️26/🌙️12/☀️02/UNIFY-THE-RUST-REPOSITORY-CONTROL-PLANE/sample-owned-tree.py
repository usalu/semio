"""🔬 Profile only the owned bounded public tree process using the host sampler."""
from pathlib import Path
import hashlib,json,os,signal,subprocess,sys,time
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();binary=Path(sys.argv[1]).resolve();tag=sys.argv[2];before=hashlib.sha256(binary.read_bytes()).hexdigest();sample=Path("/usr/bin/sample");assert sample.is_file();argv=[str(binary),"--lang=en","--json","tree","monorepo","qzxvjkqp"];p=subprocess.Popen(argv,cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,start_new_session=True);started=time.monotonic();record={"argv":argv,"pid":p.pid,"sha256":before,"sampler":str(sample)}
try:
 time.sleep(2)
 if p.poll() is not None:record.update(state="completed-before-sample",exit=p.returncode)
 else:
  out=G/"routes"/("tree-sample-"+tag+".txt");r=subprocess.run([str(sample),str(p.pid),"5","5","-file",str(out)],capture_output=True,timeout=20);record.update(samplerExit=r.returncode,samplerStderr=r.stderr.decode(errors="replace"),samplePath=str(out),aliveAfter=p.poll() is None)
finally:
 if p.poll() is None:
  os.killpg(p.pid,signal.SIGTERM)
  try:p.wait(timeout=10)
  except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()
 record.update(childExit=p.returncode,elapsedMs=round((time.monotonic()-started)*1000),stderr=p.stderr.read().decode(errors="replace")[-3000:]);assert hashlib.sha256(binary.read_bytes()).hexdigest()==before;(G/"routes"/("tree-sample-"+tag+".json")).write_text(json.dumps(record,indent=2));print(json.dumps(record))
