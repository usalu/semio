import importlib.util
import json
import sys
import time
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("promote", HERE / "promote-verified-norm-preview.py")
promote = importlib.util.module_from_spec(spec)
spec.loader.exec_module(promote)

original = promote.verify_live


def warm_then_verify(spec, label):
    with urllib.request.urlopen(promote.ORIGIN, timeout=180) as response:
        response.read()
    for attempt in range(3):
        try:
            return original(spec, label)
        except RuntimeError:
            if attempt == 2:
                raise
            time.sleep(10)


promote.verify_live = warm_then_verify
previous = json.loads(promote.ACTIVE.read_text())
if promote.reachable():
    sys.exit("Port 6033 already serves a preview")
candidate = dict(previous, interactive_service=True)
promote.verify_published(candidate)
label = f"norm-live-restore-{time.time_ns()}"
print(f"Restored verified preview PID {promote.start(candidate, label)} on {promote.ORIGIN}", flush=True)
