"""🧪 Observe the exit status that the operating system reports for each lingering-run vector, run directly and without any wrapper."""
import json
from pathlib import Path
import subprocess
import sys

for case in json.loads((Path(__file__).parent / "vectors.json").read_text(encoding="utf-8"))["cases"]:
    status = subprocess.run(case["command"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode
    print(json.dumps({"name": case["name"], "exit": 128 - status if status < 0 else status}), flush=True)
sys.exit(0)
