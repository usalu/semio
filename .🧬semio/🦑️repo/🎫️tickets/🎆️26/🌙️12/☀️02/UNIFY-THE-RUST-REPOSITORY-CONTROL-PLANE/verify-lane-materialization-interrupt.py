"""Interrupt a running native metadata read after transferring a full physical batch."""
import json, os, signal, subprocess, sys, time
from pathlib import Path
actor,root,log=sys.argv[1:]
root=Path(root)
entries=json.loads(root.with_suffix(".manifest.json").read_bytes())["entries"]
rows=[]
for path,(fingerprint,digest) in entries.items():
    if digest and digest.startswith("link:"):
        continue
    size,_,_,mode,*_=fingerprint.split(":")
    rows.append([path,int(size),mode=="x"])
    if len(rows)==8192:
        break
body=json.dumps(dict(version=1,root=str(root),rows=rows),ensure_ascii=False).encode()
baseline=time.monotonic()
plain=subprocess.run([actor,"--inventory-materialized-files-v1"],input=body,capture_output=True,timeout=30,check=True)
elapsed=time.monotonic()-baseline
assert json.loads(plain.stdout)["checked"]==len(rows)
child=subprocess.Popen([actor,"--inventory-materialized-files-v1"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
try:
    child.stdin.write(body)
    child.stdin.close()
    time.sleep(min(0.035,elapsed/5))
    assert child.poll() is None
    start=time.monotonic();child.send_signal(signal.SIGINT);code=child.wait(timeout=5)
    result=dict(baselineMs=round(1000*elapsed,2),signalMs=round(1000*(time.monotonic()-start),2),rows=len(rows),code=code,stdoutBytes=len(child.stdout.read()))
    assert code==130 and result["stdoutBytes"]==0,result
    Path(log).write_text(json.dumps(result))
finally:
    if child.poll() is None:
        child.terminate();child.wait(timeout=5)
