"""📌 Bind the compiler and public qualification inputs to one registered source receipt."""
from pathlib import Path
import hashlib,json,os,re,sys,time
sys.dont_write_bytecode=True
from verify_platform_source import verify_platform_source

log,prior,required,producer,ready=sys.argv[1:]
pid=int(producer)
t=Path(__file__).resolve().parent
r=t/"🗑️generated/routes"
while True:
    lines=Path(log).read_text(errors="replace").splitlines()
    admitted=[re.fullmatch(r"Snapshot ([0-9a-f]{12}) captured: .*?; build root (.+)\.",line) for line in lines]
    captures=[m for m in admitted if m]
    if captures:break
    os.kill(pid,0)
    time.sleep(1)
match=captures[-1]
q=Path(match[2]).resolve(strict=True)
assert q.name==match[1]
receipt=json.loads((q/".snapshot.json").read_bytes())
previous=json.loads(Path(prior).read_bytes())["materials"]
required_inputs=json.loads(Path(required).read_bytes())
materials={k:hashlib.sha256((q/k).read_bytes()).hexdigest() for k in previous.keys()|required_inputs.keys()}
assert all(materials[k]==v for k,v in required_inputs.items()),"Release did not capture all expected inputs"
seal=r/(q.name+"-platform-placement.json")
seal.write_text(json.dumps(dict(cut=str(q),receipt=receipt,materials=materials)))
subject=verify_platform_source(q,seal)
capture=r/(q.name+"-release-source.json")
capture.write_text(json.dumps(dict(cut=q.name,physicalSource=str(q),rowsSha256=subject["sourceDigest"],materials=materials,producer=pid)))
Path(ready).write_text(str(q))
print(json.dumps(subject),flush=True)
