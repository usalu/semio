"""🌊 Verify the linked Repo stream against public requesters and the decoder oracle."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

ticket=Path(__file__).resolve().parent
root=next(parent for parent in ticket.parents if (parent/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
routes=generated/"routes"
admission=(routes/"integrated-fleet-checkpoint-admission.log").read_text().splitlines()[0]
run=re.match(r"Run ([0-9TZ]+-([0-9]+)-[a-z0-9]+):",admission)
assert run
status=root/".cache/f/runs"/run.group(1)/"run.json"
while True:
    state=json.loads(status.read_bytes())
    if state["state"]=="finished":
        assert state["exitCode"]==0,state
        break
    os.kill(int(run.group(2)),0)
    time.sleep(2)
source=generated/"entry/debug/repo"
digest=hashlib.sha256(source.read_bytes()).hexdigest()
dest=generated/"cs"/("checkout-stream-"+digest[:12])/"repo"
dest.parent.mkdir(exist_ok=True)
if not dest.exists():shutil.copy2(source,dest)
assert hashlib.sha256(dest.read_bytes()).hexdigest()==digest
env=dict(os.environ,SEMIO_TEST_ARTIFACT_DIR=str(generated/"art"),SEMIO_TEST_FLEET_OUTPUT_ACTOR=str(dest),
         SEMIO_TEST_FLEET_OUTPUT_REPO=str(dest),SEMIO_TEST_FLEET_READER=str(dest))
offload=next(root.glob("*framework/*products/*repo/*modules/*library/*build/*remote-execution/*offload"))
checks=[
    ("wire",[sys.executable,ticket/"verify-fleet-output-session.py",dest,"--checkpoint"]),
    ("oracle",[sys.executable,ticket/"verify-stream-decoder-checkpoint.py",dest]),
    ("requesters",["repo","--lang=en","tools","exec","--light","bun","--","test",offload/"🔬️checkout-test/🧪️tests/🟦️.ts",offload/"🛰️remote-operation/🧪️tests/🟦️.ts"]),
]
for name,args in checks:
    with (routes/("integrated-checkout-stream-"+name+".log")).open("wb") as out:
        subprocess.run(args,cwd=root,env=env,stdout=out,stderr=subprocess.STDOUT,check=True,timeout=240)
assert hashlib.sha256(dest.read_bytes()).hexdigest()==digest
print(json.dumps(dict(binary=str(dest),sha256=digest,checks=[name for name,args in checks])),flush=True)
