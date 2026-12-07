"""🧪️ Real child-family probe for the private headless dashboard."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

root = Path.cwd()
trace = root / "probe.jsonl"
argv = sys.argv[1:]
if argv == ["--sentinel"]:
    time.sleep(20)
    (root / "probe.late").write_text("child escaped")
    sys.exit(0)
if argv == ["--once"]:
    print("body stdout tools:probe", flush=True)
    sys.exit(0)
assert argv == ["space separated", "--lang=de", "", "ß"], argv
child = subprocess.Popen([sys.executable, __file__, "--sentinel"], stdin=subprocess.DEVNULL,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
with trace.open("a") as sink:
    sink.write(json.dumps({"name": "tools", "cwd": str(root), "args": argv, "parent": os.getpid(),
                           "child": child.pid})+"\n")
print("body stdout tools:probe", flush=True)
print("real child ready for cancellation", flush=True)
try:
    time.sleep(120)
except KeyboardInterrupt:
    sys.exit(130)
sys.exit(99)
