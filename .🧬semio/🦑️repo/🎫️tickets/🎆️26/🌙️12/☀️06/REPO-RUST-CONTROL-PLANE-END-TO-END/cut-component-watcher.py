"""🛰️ Schedule focused Rust qualification as each exact dependency set becomes available."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import time

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
cut, release, log = map(Path, sys.argv[1:])
metadata = log.with_name("run.json")
probe = ticket / "cut-component-probe.py"
spec = importlib.util.spec_from_file_location("release_qualification", ticket / "held-public-qualification.py")
qualification = importlib.util.module_from_spec(spec)
assert spec.loader is not None
spec.loader.exec_module(qualification)
pending = {"adoption", "spawn"}
previous = {}
errors = {}
lost = False

while pending:
    state = json.loads(metadata.read_bytes())
    finished = state["state"] in {"finished", "failed", "cancelled"}
    if finished and (state["state"] != "finished" or state["exitCode"] != 0):
        raise SystemExit(f"Managed producer ended with exit {state['exitCode']} before remaining component evidence")
    now_lost = not finished and not qualification.producer_is_alive(int(state["pid"]))
    if now_lost and lost:
        raise SystemExit("Managed producer left before remaining component evidence")
    lost = now_lost
    for component in sorted(pending):
        child = [str(probe), component, str(cut), str(release)]
        status = subprocess.run([sys.executable, *child, "--ready"], capture_output=True, text=True)
        if status.returncode == 0:
            print(f"{component} dependency set ready", flush=True)
            test = subprocess.run(["repo", "capacity", "run", "--memory=384", "--language=en", "--",
                                   "repo", "tools", "exec", "--light", "python", "--", *child])
            if test.returncode:
                errors[component] = test.returncode
            pending.remove(component)
            continue
        detail = status.stderr.strip()
        if status.returncode != 75:
            raise SystemExit(detail)
        if previous.get(component) != detail:
            print(f"{component}: {detail}", flush=True)
            previous[component] = detail
    if pending and finished:
        raise SystemExit("The successful producer did not yield every requested component archive")
    if pending:
        time.sleep(20)

if errors:
    raise SystemExit(f"Component qualification failed: {errors}")
