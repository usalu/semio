import hashlib
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

store,scratch,*binaries=sys.argv[1:]

def sample(binary, root):
    start=time.monotonic(); stages={"docs":0}; admitted={}
    child=subprocess.Popen([binary,"--read-fleet","replica-lag",str(root),str(int(time.time()*1000)),"--attestations"],stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    with child:
        for line in child.stdout:
            record=json.loads(line); kind=record["type"]
            if kind=="attestation":
                document=record["document"]
                assert record["digest"]==hashlib.sha256(document.encode()).hexdigest()
                admitted[record["origin"]]=json.loads(document)
                stages["docs"]+=1
            elif kind in {"attestation-origins","attestations-complete","behind","complete"}: stages[kind]=round((time.monotonic()-start)*1000,1)
            if kind=="complete": stages["completeOk"]=record["complete"]
    stages["exit"]=child.returncode
    stages["content"]=hashlib.sha256(json.dumps(admitted,sort_keys=True,separators=(",",":")).encode()).hexdigest()
    return stages

with tempfile.TemporaryDirectory(prefix="attestation-plan-",dir=scratch) as area:
    fixed=Path(area); source=Path(store)
    count=0
    for path in sorted((source/"v1/origins").glob("*/attest.json")):
        if count==64: break
        if path.is_symlink() or not path.is_file(): continue
        with path.open("rb") as file: data=file.read(1048577)
        if len(data)>1048576: continue
        out=fixed / path.relative_to(source); out.parent.mkdir(parents=True,exist_ok=True); out.write_bytes(data); count+=1
    expected=None
    for attempt in range(4):
        order=list(enumerate(binaries))
        if attempt%2: order.reverse()
        for index,binary in order:
            for label,root in (("fixed",fixed),("mounted",source)):
                result=sample(binary,root)
                if label=="fixed":
                    assert result["completeOk"] and result["docs"]>0,result
                    if expected is None: expected=result["content"]
                    assert result["content"]==expected,result
                print(json.dumps({"round":attempt,"binary":index,"source":label,**result}),flush=True)
