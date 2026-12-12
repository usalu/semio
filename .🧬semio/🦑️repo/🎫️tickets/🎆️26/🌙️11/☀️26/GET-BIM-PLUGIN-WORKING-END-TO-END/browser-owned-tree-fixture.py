"""🌳️ Keep one harmless child and descendant alive for an owned cancellation check."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

marker = Path(__file__).parent / "🗑️generated" / "browser-owned-tree.json"
marker.parent.mkdir(exist_ok=True)
if len(sys.argv) > 1 and sys.argv[1] == "leaf":
    marker.write_text(json.dumps({"parent": os.getppid(), "leaf": os.getpid()}))
    print("leaf-ready", flush=True)
    time.sleep(120)
else:
    child = subprocess.Popen(["repo", "tools", "exec", "--light", "python", "--", str(Path(__file__)), "leaf"])
    print(json.dumps({"fixture": os.getpid(), "child": child.pid}), flush=True)
    child.wait(timeout=120)
