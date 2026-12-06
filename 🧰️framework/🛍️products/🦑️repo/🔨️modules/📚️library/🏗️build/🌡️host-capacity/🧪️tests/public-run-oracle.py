"""🧪 Observe the actual child grant and literal argv."""
import json
import os
from pathlib import Path
import sys
import subprocess
import time

if os.environ.get("SEMIO_CAPACITY_PROOF_READY"):
    grandchild = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(120)"])
    ready = Path(os.environ["SEMIO_CAPACITY_PROOF_READY"])
    ready.write_text(json.dumps({"pid":os.getpid(),"descendant":grandchild.pid,"grant":os.environ.get("SEMIO_HOST_CAPACITY_GRANT")}), encoding="utf-8")
    try:
        while True: time.sleep(1)
    finally:
        grandchild.terminate()
        grandchild.wait(timeout=5)
    sys.exit(0)

grant = os.environ.get("SEMIO_HOST_CAPACITY_GRANT")
gate = Path(os.environ["SEMIO_HOST_CAPACITY_DIRECTORY"])
record = json.loads((gate / "grants" / (grant + ".json")).read_text()) if grant else None
print(json.dumps({"argv":sys.argv[1:],"cwd":os.getcwd(),"grant":grant,"plan":json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN", "null")),"record":record},ensure_ascii=False),flush=True)
print("capacity-oracle-stderr",file=sys.stderr,flush=True)
sys.exit(7)
