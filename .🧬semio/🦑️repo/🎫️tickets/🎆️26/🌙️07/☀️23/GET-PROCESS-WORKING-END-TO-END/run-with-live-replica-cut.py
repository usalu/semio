import json
import os
import sys
import time
from pathlib import Path

cut = Path(".cache/f/replica-cut.json")
deadline = time.monotonic() + 480
while time.monotonic() < deadline:
    try:
        receipt = json.loads(cut.read_text())
        age = time.time() - receipt["wallMs"] / 1000
        if receipt["origin"] == "g1-m13" and 0 <= age < 12:
            print(f"Dispatching with a {age:.1f}-second-old local replica cut", flush=True)
            os.execvp("repo", ["repo", *sys.argv[1:]])
    except (OSError, ValueError, KeyError, TypeError):
        pass
    time.sleep(2)

raise SystemExit("No fresh local replica cut was published during the eight-minute observation.")
