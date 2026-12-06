import importlib.util
import json
import os
import signal
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("promote", HERE / "promote-verified-norm-preview.py")
promote = importlib.util.module_from_spec(spec)
spec.loader.exec_module(promote)
ROOT, GENERATED, ORIGIN = promote.ROOT, promote.GENERATED, promote.ORIGIN
TEST_ORIGIN = "http://127.0.0.1:6043"


def delivery(origin, label):
    env = dict(os.environ, NORM_PLAY_REPLAY_PROFILE="prototype", PLAYWRIGHT_BASE_URL=origin, PLAY_COMPONENT_RUN_NAME=label)
    result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "verify-play-components.mjs"), "delivery"],
                            cwd=ROOT, env=env, capture_output=True, text=True, timeout=400, check=True)
    return promote.deliveries(result.stdout)


def warm_verify(candidate, label):
    with urllib.request.urlopen(ORIGIN, timeout=240) as response:
        response.read()
    for attempt in range(3):
        try:
            rows = delivery(ORIGIN, label)
            if len(rows) != 5 or any(len(r["served"]) != 9 for r in rows):
                raise RuntimeError("Port 6033 does not deliver five components of nine artifacts")
            candidate["deliveries"] = rows
            promote.verify_published(candidate)
            return
        except (RuntimeError, subprocess.SubprocessError):
            if attempt == 2:
                raise
            time.sleep(10)


def launch(label, ready, release):
    env = dict(os.environ, SEMIO_TECH_PLAY_SCOPE="standards", SEMIO_TECH_PLAY_PORT="6033", SEMIO_OFFLOAD="never",
               SEMIO_AGENT="norm-preview", SEMIO_LEASE_PRIORITY="interactive",
               NORM_PLAY_HANDOFF_READY=str(ready), NORM_PLAY_HANDOFF_RELEASE=str(release))
    for key in ("SEMIO_AGENT_SESSION", "NORM_PLAY_REPLAY_SOURCE", "NORM_PLAY_REPLAY_PROFILE", "NORM_PLAY_REPLAY_COHORT"):
        env.pop(key, None)
    with (GENERATED / (label + "-server.log")).open("xb") as output:
        return subprocess.Popen(["repo", "capacity", "run", "--memory=768", "--cpu=1", "--operation=interactive-service", "--", "repo", str(HERE / "serve-play-native.ts")],
                                cwd=ROOT, env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT, start_new_session=True)


def stop_test_server():
    out = subprocess.run(["lsof", "-nP", "-iTCP:6043", "-sTCP:LISTEN", "-t"], capture_output=True, text=True).stdout.split()
    for pid in map(int, out):
        group = os.getpgid(pid)
        os.killpg(group, signal.SIGTERM)
    for _ in range(40):
        if subprocess.run(["lsof", "-nP", "-iTCP:6043", "-sTCP:LISTEN", "-t"], capture_output=True, text=True).stdout.strip() == "":
            return
        time.sleep(1)
    raise RuntimeError("The 6043 test server did not stop")


previous = json.loads(promote.ACTIVE.read_text())
label = f"norm-live-cohort-handoff-{time.time_ns()}"
candidate = dict(source="", profile="prototype", digest="live-tree", deliveries=[], cohort="full", interactive_service=True)
stop_test_server()
ready, release = GENERATED / (label + "-ready"), GENERATED / (label + "-release")
child = launch(label, ready, release)
stopping_old = False
try:
    for _ in range(2400):
        if child.poll() is not None:
            raise RuntimeError(f"The contender exited {child.returncode}")
        if ready.exists() and promote.reachable():
            stopping_old = True
            promote.stop(previous["pid"])
            release.touch(exist_ok=False)
            for _ in range(180):
                if child.poll() is not None:
                    raise RuntimeError(f"The contender exited {child.returncode}")
                if promote.reachable():
                    warm_verify(candidate, label + "-delivery")
                    record = dict(candidate, pid=child.pid)
                    temporary = promote.ACTIVE.with_name(promote.ACTIVE.name + f".{os.getpid()}")
                    temporary.write_text(json.dumps(record) + "\n")
                    temporary.replace(promote.ACTIVE)
                    print(f"Handed 6033 to the live prototype cohort, PID {child.pid}; 45 hashes verified", flush=True)
                    sys.exit(0)
                time.sleep(1)
            raise RuntimeError("The contender did not serve 6033")
        time.sleep(1)
    raise RuntimeError("The contender could not pre-admit")
except BaseException:
    if child.poll() is None:
        os.killpg(child.pid, signal.SIGTERM)
        child.wait(timeout=45)
    if stopping_old and not promote.reachable():
        print("Restoring the previous verified preview", flush=True)
        print(f"Restored PID {promote.start(previous, label + '-restore')}", flush=True)
    raise
