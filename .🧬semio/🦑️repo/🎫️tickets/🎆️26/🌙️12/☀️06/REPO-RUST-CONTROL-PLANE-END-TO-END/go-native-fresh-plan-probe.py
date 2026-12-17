"""🌱 Bound a fresh Go task plan and require the native selected-source marker."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

owner = "@semio-tech/repo-launcher-go"
mode = sys.argv[2] if len(sys.argv) > 2 else "prototype"
if mode not in {"implicit", "prototype", "release"}:
    raise SystemExit("Expected implicit, prototype, or release")
configuration = "prototype" if mode == "implicit" else mode
target = owner + ":test:" + configuration
selector = owner + ":test" if mode == "implicit" else target
marker = "run.native-fresh-direct.served"
env = dict(os.environ)
for variable in ("SEMIO_REPO_SEAL", "SEMIO_RUNTIME", "SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID",
                 "SEMIO_BUILD_MODE", "SEMIO_BUILD_PARALLEL", "SEMIO_OFFLOAD", "SEMIO_BUILD_REUSE_GRAPH",
                 "SEMIO_BUILD_GRAPH_PATH", "SEMIO_BUILD_GRAPH_DIGEST", "SEMIO_BUILD_TASK_PLAN_REPLY", "SEMIO_BUILD_PLAN_REPLY"):
    env.pop(variable, None)
env.update(SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="json")
program = sys.argv[1] if len(sys.argv) > 1 else "repo"

def heads():
    result = {}
    for branch in ("m", "native"):
        path = Path(".cache/b/g") / branch / "generations/current.json"
        if path.is_file():
            observed = path.stat()
            with path.open("rb") as stream:
                result[branch] = (observed.st_dev, observed.st_ino, observed.st_mtime_ns, file_digest(stream, "sha256").hexdigest())
    return result

before = heads()
command = [program, "run", selector, "--tool=semio", "--graph-policy=fresh", "--dry-run", "--exclude-dependencies"]
kwargs = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {"start_new_session": True}
start = time.monotonic()
with subprocess.Popen(command, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, **kwargs) as child:
    try:
        stdout, stderr = child.communicate(timeout=18)
    except subprocess.TimeoutExpired:
        child.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
        try:
            stdout, stderr = child.communicate(timeout=4)
        except subprocess.TimeoutExpired:
            child.kill()
            stdout, stderr = child.communicate(timeout=4)
        raise SystemExit("Native selected-source deadline exceeded before a verified plan")
    if child.returncode:
        raise SystemExit(f"Plan refused with status {child.returncode}")

profiles = []
for line in stderr.splitlines():
    try:
        value = json.loads(line)
    except json.JSONDecodeError:
        continue
    if isinstance(value, dict) and isinstance(value.get("rows"), list):
        profiles.extend(value["rows"])
native = [row for row in profiles if row.get("phase") == marker]
if len(native) != 1:
    raise SystemExit("Selected-source marker absent from the returned plan")
start_json = next((index for index, character in enumerate(stdout) if character == "{" and (index == 0 or stdout[index-1] == "\n")), None)
assert start_json is not None
plan, _ = json.JSONDecoder().raw_decode(stdout[start_json:])
expected = {
    "tasks": {
        "roots": [target],
        "tasks": {target: {"id": target, "target": {"project": owner, "target": "test", "configuration": configuration}}},
        "dependencies": {target: []},
        "continuousDependencies": {target: []},
    },
    "selected": [target],
}
assert plan == expected, plan
assert heads() == before, "the current graph heads changed while the plan was read"
print(json.dumps({"task": target, "selector": selector, "native": native[0], "elapsedMilliseconds": round((time.monotonic()-start)*1000), "heads": len(before)}))
