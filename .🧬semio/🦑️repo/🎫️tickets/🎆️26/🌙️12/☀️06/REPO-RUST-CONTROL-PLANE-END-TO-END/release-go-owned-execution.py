"""🧪 Exercise the ordinary cache-eligible Go launcher route on a verified release."""
from importlib.util import module_from_spec,spec_from_file_location
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode=True
here=Path(__file__).parent
spec=spec_from_file_location("public_qualification",here/"held-public-qualification.py")
qualification=module_from_spec(spec)
spec.loader.exec_module(qualification)
release,smoke=map(Path,sys.argv[1:3])
qualification.wait_for_run(release)
qualification.wait_for_run(smoke)
binary,digest=qualification.qualification(release,frozen=True)
target="@semio-tech/repo-launcher-go:test"
arguments=(binary,"run",target,"--tool=semio","--exclude-dependencies","--language=en")
env=dict(os.environ)
for name in ("SEMIO_REPO_PROFILE","SEMIO_RUNTIME","SEMIO_REPO_SEAL","SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SOURCE_SNAPSHOT_REUSE"):
    env.pop(name,None)
env["SEMIO_LANGUAGE"]="en"
print(json.dumps({"test":target,"sha256":digest,"attempts":2}),flush=True)
with tempfile.TemporaryDirectory(dir=here/"🗑️generated",prefix="gp-") as directory:
    for attempt in (1,2):
        output=Path(directory,str(attempt))
        started=time.monotonic()
        with output.open("xb") as transcript:
            status=subprocess.run(arguments,stdout=transcript,stderr=subprocess.STDOUT,env=env,check=False).returncode
        events=[]
        run_ids=[]
        go_results=0
        up_to_date=False
        with output.open(errors="replace") as transcript:
            for line in transcript:
                if line.startswith("Run ") and re.fullmatch(r"Run \d{8}T\d{9}Z-\d+-[a-z0-9]+",line.partition(":")[0]):
                    run_ids.append(line.partition(":")[0].removeprefix("Run "))
                if line.startswith("[semio] ") and f"{target}:" in line and "(1/1)" in line:
                    fields=line.split()
                    if len(fields)>2 and fields[2].startswith(target+":"):
                        events.append(fields[1])
                if line.startswith("Up to date: 1 task(s) have the recorded key") and "the build tool was not asked." in line:
                    up_to_date=True
                if re.match(r"^ok\s+github\.com/usalu/semio/repo/launcher\s+",line): go_results+=1
        print(json.dumps({"attempt":attempt,"status":status,"elapsed_ms":round((time.monotonic()-started)*1000),
                          "settlements":events,"go_results":go_results,"up_to_date":up_to_date,"run_ids":run_ids,
                          "log_bytes":output.stat().st_size}),flush=True)
        if status!=0: raise SystemExit(status)
        if attempt==1 and len(events)!=1: raise RuntimeError("The exact single Go scheduler settlement was not observed.")
        if attempt==2 and len(events)!=1 and not up_to_date: raise RuntimeError("The exact Go workload was neither settled by the scheduler nor recovered from its recorded key.")
    if qualification.qualification(release,frozen=True)!=(binary,digest):
        raise RuntimeError("The qualified frontend moved during the paired Go proof.")
