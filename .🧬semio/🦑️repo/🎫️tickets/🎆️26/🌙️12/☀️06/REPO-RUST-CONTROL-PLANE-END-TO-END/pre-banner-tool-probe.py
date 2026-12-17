"""⏱️ Observe read-only Python version requests before their Repo run banners."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess
import sys
import time

root = Path(sys.argv[1]).resolve(strict=True)
outside = Path(sys.argv[2]).resolve(strict=True)
cases = [
    ("inside-implicit", root, False, False),
    ("inside-explicit-env", root, True, False),
    ("outside-explicit-env", outside, True, False),
    ("outside-explicit-option", outside, False, True),
]

def observe(label, cwd, resource_environment, resource_option):
    env = dict(os.environ)
    for name in ("SEMIO_WORKSPACE_ROOT", "REPO_ROOT", "SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TICKET_FOLDER"):
        env.pop(name, None)
    env.update(SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="json")
    if resource_environment:
        env["SEMIO_WORKSPACE_ROOT"] = str(root)
    command = ["repo", *(["--repo", str(root)] if resource_option else []), "tools", "exec", "--light",
               f"--cwd={root}", "python", "--", "--version"]
    start = time.monotonic()
    child = subprocess.Popen(command, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    with ThreadPoolExecutor(max_workers=2) as threads:
        def collect(pipe):
            with pipe:
                return [(round((time.monotonic()-start)*1000), line.strip()) for line in pipe]
        stdout = threads.submit(collect, child.stdout)
        stderr = threads.submit(collect, child.stderr)
        try:
            status = child.wait(timeout=8)
        except subprocess.TimeoutExpired:
            child.terminate()
            try:
                child.wait(timeout=2)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=2)
            status = "timeout"
        output = [*stdout.result(timeout=3), *stderr.result(timeout=3)]
    banner = next((ms for ms, line in output if line.startswith("Run ") and "output and log" in line), None)
    profiles = []
    for _, line in output:
        if not line.startswith("{"):
            continue
        try:
            profile = json.loads(line)
        except ValueError:
            continue
        if not isinstance(profile.get("rows"), list):
            continue
        relevant = {"mesh.ensure", "boot.installation", "cli.native", "cli.native.handler",
                    "selection.fast", "selection.entrypoint", "cli.dispatch"}
        profiles.append({row["phase"]: row["duration"] for row in profile["rows"] if row["phase"] in relevant})
    return {"case": label, "status": status, "bannerMs": banner,
            "python": any(line.startswith("Python ") for _, line in output),
            "promotionNotice": any("[implementation]" in line for _, line in output),
            "elapsedMs": round((time.monotonic()-start)*1000), "profiles": profiles}

for case in cases:
    print(json.dumps(observe(*case)), flush=True)
