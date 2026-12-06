"""🚀 Submit one registered release after the shared Rust and TypeScript checks succeed."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time

ticket=Path(__file__).resolve().parent
routes=ticket/"🗑️generated/routes"
workspace=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
expected=Path(sys.argv[1]).resolve(strict=True)
materials=json.loads(expected.read_bytes())
def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()
def receipt(name):
    file=routes/name
    while not file.exists():
        time.sleep(3)
    return json.loads(file.read_bytes())
ts=receipt("managed-scope-tsc-final.json")
assert ts["exitCode"]==0 and ts["rootCount"]==16 and ts["diagnosticCount"]==0 and ts["inputsStable"] is True
assert len({r["path"] for r in ts["rootFiles"]})==16
assert digest(routes/"managed-scope-tsc-final.log")==ts["logSha256"]
integrated=receipt("dashboard-elapsed-integrated-subjects.json")
for key in ("repo","semio"):
    binary=Path(integrated[key]["path"])
    assert binary.name==key and not binary.is_symlink() and digest(binary)==integrated[key]["sha256"]
for name,sha in materials.items():
    assert digest(workspace/name)==sha,name
label="registered-managed-dashboard-"+digest(expected)[:12]
log=routes/(label+".log")
with log.open("xb") as output:
    producer=subprocess.Popen(["repo","--lang=en","run","repo-mcp:build:release"],cwd=workspace,stdout=output,stderr=subprocess.STDOUT)
    while not (log.stat().st_size and b"\n" in log.open("rb").readline()):
        if producer.poll() is not None:raise RuntimeError("registered release stopped before run identity")
        time.sleep(.25)
    with (routes/(label+"-qualification.log")).open("xb") as audit:
        observer=subprocess.Popen([sys.executable,ticket/"qualify-registered-fleet-release.py",log,expected,"--fleet-stream","--checkpoint"],cwd=workspace,stdout=audit,stderr=subprocess.STDOUT)
        producer_exit=producer.wait()
        observer_exit=observer.wait()
        print(json.dumps({"producer":producer_exit,"observer":observer_exit,"materials":len(materials),"log":str(log)}),flush=True)
        sys.exit(producer_exit or observer_exit)
