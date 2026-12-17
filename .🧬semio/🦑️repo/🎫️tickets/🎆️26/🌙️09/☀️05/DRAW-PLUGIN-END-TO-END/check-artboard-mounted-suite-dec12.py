"""🧪 Run mounted tests individually so aborts cannot hide later cases."""
from hashlib import sha256
from pathlib import Path
import json
import os
import subprocess
import sys

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
executable = (generated / sys.argv[1] / "mounted-test").resolve()
assert executable.is_relative_to(generated)
scene = (Path.cwd() / sys.argv[2]).resolve()
if os.name == "posix":
    import resource
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
environment = dict(os.environ, RUST_MIN_STACK="8388608",
                   DRAW_VISIBLE_FUEL="16", DRAW_ARTBOARD_METERED_CASES=str(ticket / "artboard-metered-cases-dec12.json"),
                   DRAW_VIEWER_PAIR_CASES=str(ticket / "viewer-paired-lane-cases-dec12.json"),
                   CARGO_MANIFEST_DIR=str(scene / "🧵️mounted/📦️packages/🦀️rust"))
names = subprocess.run([executable, "--list"], check=True, capture_output=True, text=True, env=environment).stdout
assert names.count(": test") > 10
out = {}
for row in names.splitlines():
    if not row.endswith(": test"):
        continue
    name = row.removesuffix(": test")
    try:
        result = subprocess.run([executable, "--exact", name, "--test-threads=1", "--nocapture"],
                                text=True, capture_output=True, env=environment, timeout=15)
        log = result.stdout + result.stderr
        first = next((line for line in log.splitlines() if "panicked at" in line), "")
        index = log.find(first) if first else 0
        out[name] = {"exit": result.returncode, "accepted": result.returncode == 0 and "1 passed;" in result.stdout, "failure": log[index:index+360].strip() if result.returncode else ""}
    except subprocess.TimeoutExpired:
        out[name] = {"exit": None, "accepted": False, "failure": "15-second isolated case bound reached"}
    print(name, out[name]["exit"], flush=True)
data = {"builder": sys.argv[1], "executable": sha256(executable.read_bytes()).hexdigest(), "results": out}
previous = json.loads((generated / "draw-mounted-suite-matrix-dec12.json").read_text())["composite-control"]["results"]
same = sorted(out.keys() & previous.keys())
data["previous_common"] = len(same)
data["fixed"] = [name for name in same if out[name]["accepted"] and not previous[name]["accepted"]]
data["still_failing"] = [name for name in same if not out[name]["accepted"] and not previous[name]["accepted"]]
data["regressions"] = [name for name in same if not out[name]["accepted"] and previous[name]["accepted"]]
(generated / ("draw-artboard-" + sys.argv[1] + "-matrix-dec12.json")).write_text(json.dumps(data, ensure_ascii=False, indent=2))
print({k:v for k,v in data.items() if k != "results"})
