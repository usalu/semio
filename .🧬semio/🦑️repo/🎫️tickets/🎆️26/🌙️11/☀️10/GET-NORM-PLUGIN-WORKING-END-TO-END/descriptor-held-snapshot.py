import json, os, subprocess, sys
from pathlib import Path
root = Path.cwd()
script = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts"
step = "norm-release-descriptor-20261213"
result = subprocess.run(["repo", str(script), "capture", "--workspace=" + str(root), "--step=" + step, "--owner=" + str(os.getpid())], stdout=subprocess.PIPE, text=True, check=True)
lines = [line for line in result.stdout.splitlines() if line.startswith("{")]
snapshot = json.loads(lines[-1])
print("HELD_SNAPSHOT", snapshot["root"], snapshot["digest"], flush=True)
env = dict(os.environ, SEMIO_FLEET_FETCH="off", SEMIO_FLEET_STORE_ROOT="")
completed = subprocess.run(["repo", "components", "describe", "norm", "norm-energy", "--profile", "release", "--facet", "model", "--snapshot-root", snapshot["root"]], env=env)
sys.exit(completed.returncode)
