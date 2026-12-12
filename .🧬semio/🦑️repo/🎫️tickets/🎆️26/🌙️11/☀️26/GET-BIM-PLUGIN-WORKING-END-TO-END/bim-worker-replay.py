"""🛰️ Run both registered BIM Stdio test files once the exact worker is installed."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import time


cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("source_digest")
cli.add_argument("source_root")
cli.add_argument("previous_generation")
cli.add_argument("wait_seconds", type=int, choices=range(1, 3601), metavar="1..3600")
options = cli.parse_args()
pointer = Path.home() / ".local/share/semio/repo/current.json"
deadline = time.monotonic() + options.wait_seconds
while json.loads(pointer.read_bytes())["generation"] == options.previous_generation:
    remaining = deadline - time.monotonic()
    if remaining <= 0:
        print("Release verification deadline reached.")
        sys.exit(3)
    time.sleep(min(8, remaining))

checker = Path(__file__).with_name("bim-worker-installed-check.py")
verified = subprocess.run(
    [sys.executable, "-u", str(checker), options.source_digest, options.source_root, options.previous_generation],
    check=True,
    stdout=subprocess.PIPE,
    text=True,
)
print(verified.stdout.strip(), flush=True)
ready = json.loads(verified.stdout)
if ready["state"] != "ready":
    raise SystemExit("Required installed worker verification is missing.")

test_root = Path("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧪️tests")
env = {**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}
exit_code = 0
for name in ("🗂️registered-surfaces", "🏗️ifc-round-trip"):
    if json.loads(pointer.read_bytes())["generation"] != ready["generation"]:
        raise SystemExit("Active worker changed before registered replay.")
    route = test_root / name / "🦀️.rs"
    print(json.dumps({"state": "starting-registered-replay", "route": str(route)}, ensure_ascii=False), flush=True)
    result = subprocess.run([ready["binary"], "test-file", "--", str(route)], check=False, env=env)
    print(json.dumps({"state": "registered-route-exit", "route": str(route), "status": result.returncode}, ensure_ascii=False), flush=True)
    if result.returncode != 0:
        exit_code = 1

sys.exit(exit_code)
