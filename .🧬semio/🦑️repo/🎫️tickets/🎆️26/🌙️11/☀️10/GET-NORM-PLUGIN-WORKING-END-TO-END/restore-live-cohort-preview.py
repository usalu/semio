import importlib.util
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("promote", HERE / "promote-verified-norm-preview.py")
promote = importlib.util.module_from_spec(spec)
spec.loader.exec_module(promote)


def launch():
    env = dict(os.environ, SEMIO_TECH_PLAY_SCOPE="standards", SEMIO_TECH_PLAY_PORT="6033", SEMIO_OFFLOAD="never",
               SEMIO_AGENT="norm-preview", SEMIO_LEASE_PRIORITY="interactive")
    for key in ("SEMIO_AGENT_SESSION", "NORM_PLAY_REPLAY_SOURCE", "NORM_PLAY_REPLAY_PROFILE", "NORM_PLAY_REPLAY_COHORT"):
        env.pop(key, None)
    label = f"norm-live-restore-{time.time_ns()}"
    with (promote.GENERATED / (label + "-server.log")).open("xb") as output:
        child = subprocess.Popen(
            ["repo", "capacity", "run", "--memory=768", "--cpu=1", "--operation=interactive-service", "--", "repo", str(HERE / "serve-play-native.ts")],
            cwd=promote.ROOT, env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
    return child, env


def await_http(child):
    for _ in range(3600):
        if child.poll() is not None:
            raise RuntimeError(f"The preview exited {child.returncode}")
        if promote.reachable():
            return
        time.sleep(1)
    raise RuntimeError("The preview did not reach HTTP 200")


def record(child, env):
    for _ in range(3):
        if subprocess.run(["repo", "tools", "exec", "python", "--", str(HERE / "record-live-cohort-preview.py")], env=dict(env, PREVIEW_PID=str(child.pid)), timeout=500).returncode == 0:
            print(f"Restored live prototype preview PID {child.pid} on {promote.ORIGIN}", flush=True)
            return
        time.sleep(10)
    print(f"The preview PID {child.pid} serves 6033 but its hashes were not recorded", file=sys.stderr, flush=True)


def serve_once():
    child, env = launch()
    try:
        await_http(child)
    except BaseException:
        if child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
            child.wait(timeout=45)
        raise
    record(child, env)
    return child


def main():
    if promote.reachable():
        sys.exit("Port 6033 already serves a preview")
    if "--supervise" not in sys.argv[1:]:
        serve_once()
        return
    delay = 5
    while True:
        started = time.monotonic()
        try:
            serve_once().wait()
            print("The preview exited; the liveness check or the host ended it", file=sys.stderr, flush=True)
        except RuntimeError as failure:
            print(failure, file=sys.stderr, flush=True)
        delay = 5 if time.monotonic() - started > 600 else min(delay * 2, 300)
        time.sleep(delay)


if __name__ == "__main__":
    main()
