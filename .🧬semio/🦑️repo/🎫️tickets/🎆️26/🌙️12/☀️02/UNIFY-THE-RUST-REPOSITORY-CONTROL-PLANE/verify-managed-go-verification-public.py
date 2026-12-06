"""🏁 Compare public managed Go verification on immutable native frontends."""
from hashlib import sha256
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

baseline,candidate,root,record,materials=map(Path,sys.argv[1:6])
timeout=180
rows=[]
for row in json.loads(materials.read_bytes()):
    assert sha256((root/row["path"]).read_bytes()).hexdigest()==row["sha256"],row
environment={key:value for key,value in os.environ.items() if key not in {
    "SEMIO_REPO_BINARY","SEMIO_TOOL_REPORT_EXECUTABLE","SEMIO_SOURCE_SNAPSHOT_MODE",
}}
environment["SEMIO_REPO_PROFILE"]="1"
for index,language in enumerate(("en","de")):
    completed={}
    subjects=(("candidate",candidate),("baseline",baseline))
    for label,binary in subjects if index==0 else subjects[::-1]:
        name=f"{record.stem}-{label}-{language}"
        out,err=(record.parent/f"{name}.{suffix}" for suffix in ("out","err"))
        command=[str(binary),"--repo",str(root),"--lang="+language,"tools","verify","go"]
        start=time.monotonic()
        with out.open("wb") as stdout,err.open("wb") as stderr:
            child=subprocess.Popen(command,cwd=root,env=environment,stdout=stdout,stderr=stderr)
            try:
                child.wait(timeout=timeout)
                expired=False
            except subprocess.TimeoutExpired:
                expired=True
                if os.name=="posix": child.send_signal(signal.SIGINT)
                else: child.terminate()
                try:child.wait(timeout=12)
                except subprocess.TimeoutExpired:child.kill();child.wait(timeout=5)
        diagnostics=err.read_bytes()
        row={"role":label,"language":language,"exit":child.returncode,
             "elapsedMs":(time.monotonic()-start)*1000,"expired":expired,
             "nativeVerdict":b"tools.verify.native-go-verdict.served" in diagnostics,
             "stdout":str(out),"stderr":str(err)}
        rows.append(row)
        record.write_text(json.dumps(rows,indent=2))
        print(json.dumps(row),flush=True)
        assert not expired and child.returncode==0,diagnostics.decode(errors="replace")[-3500:]
        assert row["nativeVerdict"]==(label=="candidate"),diagnostics.decode(errors="replace")[-3500:]
        completed[label]=out.read_bytes()
    assert completed["baseline"]==completed["candidate"],(language,completed)
