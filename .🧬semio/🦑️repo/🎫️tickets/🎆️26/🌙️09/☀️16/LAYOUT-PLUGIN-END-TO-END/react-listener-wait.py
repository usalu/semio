"""🔎 Wait for the owned Layout listener before admitting the real browser journey."""
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time
import urllib.error
import urllib.request

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = ticket / "🗑️generated" / (sys.argv[1] if len(sys.argv) > 1 else "layout-react-live-after-recall.log")
deadline = time.monotonic() + 7200
offset = 0
pending = ""
while time.monotonic() < deadline:
    if source.exists():
        with source.open(encoding="utf-8", errors="replace") as stream:
            stream.seek(offset)
            pending += stream.read()
            offset = stream.tell()
        lines = pending.split("\n")
        pending = lines.pop()
        for line in lines:
            match = re.search(r"\[dev\] serving layout for agent \S+ at (http://127\.0\.0\.1:\d+)", line)
            if not match:
                continue
            base = match.group(1)
            print(f"Listener reported: {base}", flush=True)
            for attempt in range(30):
                try:
                    with urllib.request.urlopen(base + "/", timeout=3) as response:
                        if response.status == 200:
                            break
                except (urllib.error.URLError, TimeoutError):
                    time.sleep(1)
            else:
                print("Listener did not answer HTTP 200", flush=True)
                sys.exit(1)
            env = dict(os.environ, SEMIO_PROBE_URL=base + "/?plugin=layout&example=demo", SEMIO_PROBE_OUT="layout-react-live-recall", NODE_PATH=str(ticket / "🗑️generated/browser-deps/node_modules"))
            print("Listener answered; starting managed journey", flush=True)
            result = subprocess.run(["repo", "tools", "exec", "bun", "--", str(ticket / "browser-react-journey.mjs")], cwd=root, env=env)
            sys.exit(result.returncode)
    time.sleep(3)
print("Timed out waiting for the owned listener", flush=True)
sys.exit(124)
