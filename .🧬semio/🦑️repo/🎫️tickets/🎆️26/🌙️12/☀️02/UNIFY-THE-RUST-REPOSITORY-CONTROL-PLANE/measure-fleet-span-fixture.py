import json
import os
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

binary,scratch=sys.argv[1:]
with tempfile.TemporaryDirectory(prefix="span-load-",dir=scratch) as area:
    root=Path(area); store=root/"store"; workspace=root/"workspace"
    (workspace/".cache/f").mkdir(parents=True)
    expected=[]; ranges=[]
    for index in range(16):
        origin=f"g1-{index:02}"
        journal=store/f"v1/origins/{origin}/segments/000000000000.jsonl"
        journal.parent.mkdir(parents=True)
        size=0
        with journal.open("wb") as writer:
            for item in range(1600):
                path=f"ordinary/tasks/{index:02}/{item:05}/owned.txt"
                row=dict(version=1,hlc=f"1796305200000-000000-{origin}",operation="put",path=path,base=None,sha256="a"*64,bytes=100,executable=False)
                data=json.dumps(row,separators=(",",":")).encode()+b"\n"
                size+=writer.write(data)
                expected.append(path)
        ranges.append(dict(origin=origin,start=dict(segment=0,bytes=0),head=dict(segment=0,bytes=size)))
    environment={key:value for key,value in os.environ.items() if key!="SEMIO_MACHINE_STATE_DIRECTORY"}
    args=[binary,"--read-fleet","replica-tail",str(store),"1796305200000"]
    def trial(cached):
        request={"ranges":ranges}
        if cached: request["workspace"]=str(workspace)
        started=time.monotonic()
        result=subprocess.run(args,input=json.dumps(request).encode(),capture_output=True,env=environment,timeout=12,check=True)
        elapsed=(time.monotonic()-started)*1000
        rows=[json.loads(line) for line in result.stdout.splitlines()]
        assert rows[-1]=={"type":"complete","complete":True},rows[-1]
        assert [path for frame in rows[:-1] for path in frame["paths"]]==expected
        return round(elapsed,1)
    cold=trial(True)
    receipts={path.name:path.stat().st_mtime_ns for path in (workspace/".cache/f/lw").glob("*.data")}
    assert len(receipts)==16
    before=[]; warm=[]
    for iteration in range(5):
        if iteration%2==0: before.append(trial(False)); warm.append(trial(True))
        else: warm.append(trial(True)); before.append(trial(False))
    assert receipts=={path.name:path.stat().st_mtime_ns for path in (workspace/".cache/f/lw").glob("*.data")}
    print(json.dumps({"origins":16,"paths":len(expected),"coldMs":cold,"unwitnessedMedianMs":statistics.median(before),"warmMedianMs":statistics.median(warm),"before":before,"warm":warm,"retainedReceipts":len(receipts)}))
