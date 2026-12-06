"""⌨️ Run dashboard keyboard witnesses once the registered observer freezes the requested release."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import tempfile
from release_subject import identify

ticket=Path(__file__).resolve().parent
routes=ticket/"🗑️generated/routes"
source=sys.argv[1]
cut=Path.cwd()/".cache/s"/source[:12]
assert json.loads((cut/".snapshot.json").read_bytes())["digest"]==source
log=routes/("fleet-release-"+source[:12]+"-macos-qualification.log")
deadline=time.monotonic()+3600
while time.monotonic()<deadline:
    first=log.read_bytes().partition(b"\n") if log.is_file() else (b"",b"",b"")
    lines=[first[0].decode()] if first[1] else []
    if lines:
        candidate=Path(lines[0])
        if not candidate.is_absolute() or identify(candidate)["sourceDigest"]!=source:
            raise ValueError("Exact registered release subject required")
        break
    time.sleep(3)
else:
    raise TimeoutError("No frozen subject published within the release window")
run=Path(tempfile.mkdtemp(prefix="keyboard-"+source[:12]+"-",dir=routes))
print(run,flush=True)
for language,workload in [("de","fleet"),("en","tools"),("en","go")]:
    with (run/(language+"-"+workload+"-journey.log")).open("xb") as result:
        subprocess.run([sys.executable,ticket/"verify-dashboard-tracked-command.py",language,candidate,source],stdout=result,stderr=subprocess.STDOUT,env=dict(os.environ,SEMIO_PROOF_DASHBOARD_WORKLOAD=workload),timeout=3750,check=True)
