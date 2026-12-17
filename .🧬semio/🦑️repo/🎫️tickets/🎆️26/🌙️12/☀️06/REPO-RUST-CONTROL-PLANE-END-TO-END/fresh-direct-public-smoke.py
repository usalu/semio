"""🌱️ Compare the held native executable's fresh dry runs with the prior Semio plans."""
from pathlib import Path
import hashlib
import json
import mmap
import os
import re
import subprocess
import sys

owner = "@leutwiler/realparts-of-powers-z-n"
marker = "run.native-fresh-direct.served"
modes = ("prototype", "release")
baseline = {
    "prototype": ".cache/f/runs/20261216T035259519Z-64568-iiedo3/output.log",
    "release": ".cache/f/runs/20261216T035306490Z-64820-pr9t9m/output.log",
}

def heads():
    result = {}
    for branch in ("m", "native"):
        path = Path(".cache/b/g") / branch / "generations/current.json"
        if path.is_file():
            observed = path.stat()
            result[branch] = (observed.st_dev, observed.st_ino, observed.st_mtime_ns, hashlib.sha256(path.read_bytes()).hexdigest())
    assert result.keys() == {"m", "native"}, result
    return result

def plan(output):
    at = re.search(r"(?m)^\{$", output)
    assert at, output
    return json.JSONDecoder().raw_decode(output[at.start():])[0]

def profiles(output):
    for line in output.splitlines():
        if line.startswith("{"):
            try:
                value = json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(value, dict) and isinstance(value.get("rows"), list):
                yield value["rows"]

if len(sys.argv) not in (2, 4):
    raise SystemExit("Pass the held executable and optionally the prototype and release baseline JSON logs")
executable = Path(sys.argv[1]).resolve(strict=True)
with executable.open("rb") as binary, mmap.mmap(binary.fileno(), 0, access=mmap.ACCESS_READ) as image:
    assert image.find(marker.encode()) >= 0, "Held executable did not contain the fresh-direct route"
if len(sys.argv) == 4:
    baseline = dict(zip(modes, sys.argv[2:], strict=True))
environment = dict(os.environ)
for variable in [
    "SEMIO_REPO_SEAL", "SEMIO_RUNTIME", "SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID",
    "SEMIO_BUILD_MODE", "SEMIO_BUILD_PARALLEL", "SEMIO_OFFLOAD", "SEMIO_BUILD_REUSE_GRAPH",
    "SEMIO_BUILD_GRAPH_PATH", "SEMIO_BUILD_GRAPH_DIGEST", "SEMIO_BUILD_TASK_PLAN_REPLY", "SEMIO_BUILD_PLAN_REPLY",
]:
    environment.pop(variable, None)
environment.update(SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="json")
before = heads()
for mode in modes:
    task = f"{owner}:build:{mode}"
    command = [str(executable), "run", task, "--tool=semio", "--graph-policy=fresh", "--dry-run", "--exclude-dependencies"]
    try:
        result = subprocess.run(command, env=environment, capture_output=True, text=True, timeout=55)
    except subprocess.TimeoutExpired as failure:
        assert heads() == before, f"{mode}: a graph head moved"
        raise SystemExit((mode, "held command timed out", failure.stdout, failure.stderr)) from failure
    assert heads() == before, f"{mode}: a graph head moved"
    assert result.returncode == 0, (mode, result.returncode, result.stdout, result.stderr)
    profiles_with_marker = [rows for rows in profiles(result.stderr) if any(row["phase"] == marker for row in rows)]
    assert len(profiles_with_marker) == 1, (mode, "native marker absent or ambiguous", result.stderr)
    assert not any(row["phase"] == "door.runtime" and row.get("detail") == "build" for row in profiles_with_marker[0]), (
        mode, "fallback runtime started", result.stderr)
    expected = plan(Path(baseline[mode]).read_text())
    actual = plan(result.stdout)
    assert actual == expected, (mode, actual, expected)
    print(f"{mode}: matched the complete old Semio plan and observed {marker}", flush=True)

for branch, (_, _, _, digest) in before.items():
    print(f"{branch} public head unchanged: {digest}")
