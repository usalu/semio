from pathlib import Path
import json, os, signal, subprocess, sys, threading, time

sys.dont_write_bytecode = True
from hub_observer_policy import READINESS_TIMEOUT_STATUS, authenticated_status, owner_identity_valid, supervise_continuations

here = Path(__file__).resolve().parent
root = here.parents[6]
generated = here / "🗑️generated"
name = sys.argv[1]
if not name.replace("-", "").isalnum(): raise ValueError("invalid attempt")
owner_dir = generated / (name + "-owner")
owner_dir.mkdir(mode=0o700)
log = owner_dir / "owner.log"
pid_marker = owner_dir / "owner.pid"
exit_marker = owner_dir / "owner.exit"
environment = dict(os.environ, SEMIO_OFFLOAD="never", S_HUB_CONTINUATION_READY_SECONDS="21600", CARGO_BUILD_JOBS="1", SEMIO_COMPILER_PARALLELISM="1")
environment.pop("SEMIO_SCRIPT_CAPABILITIES", None)
os.umask(0o077)
with log.open("xb") as sink:
    command = ["repo", "dev", "hub", "http://127.0.0.1:8789", "--packages", "stdio,stdio-text,gis,sourcing,space"]
    cut = environment.pop("S_HUB_EXACT_SOURCE_CUT", None)
    if cut is not None:
        if len(cut) != 64 or any(c not in "0123456789abcdef" for c in cut): raise ValueError("invalid source cut")
        command.append("--source-cut=" + cut)
    scheduler_cut = environment.pop("S_HUB_SCHEDULER_CUT", None)
    if scheduler_cut is not None:
        if cut is None or len(scheduler_cut) != 64 or any(c not in "0123456789abcdef" for c in scheduler_cut): raise ValueError("invalid scheduler cut")
        command.append("--scheduler-cut=" + scheduler_cut)
    owner = subprocess.Popen(command, cwd=root, env=environment, stdin=subprocess.DEVNULL, stdout=sink, stderr=subprocess.STDOUT, start_new_session=True)
    pid_marker.write_text(str(owner.pid))
    def record_exit():
        code = owner.wait()
        exit_marker.write_text(str(code))
    threading.Thread(target=record_exit, daemon=True).start()
    birth = subprocess.check_output(["ps", "-p", str(owner.pid), "-o", "lstart="], text=True).strip()
    print(f"Hub owner started: pid {owner.pid}; attempt {name}", flush=True)
    continuations = []
    owner_log_identity = (os.fstat(sink.fileno()).st_dev, os.fstat(sink.fileno()).st_ino)
    def owner_valid():
        return len(name) <= 61 and owner_identity_valid(
            owner.pid, birth, owner_log_identity, lambda: owner.poll() is None,
            pid_marker, exit_marker, log, generated / "hub-continuation-lock",
            lambda pid: subprocess.check_output(["ps", "-p", str(pid), "-o", "lstart="], text=True).strip())
    def launch(index, wait):
        attempt = name if index == 0 else name + "-r1"
        child_environment = dict(environment, S_HUB_CONTINUATION_READY_SECONDS=str(wait))
        child_environment.pop("S_HUB_EXPECTED_SOURCE_DIGEST", None)
        if cut is not None: child_environment["S_HUB_EXPECTED_SOURCE_DIGEST"] = cut
        child = subprocess.Popen(["repo", "tools", "exec", "--light", "python", "--", str(here / "hub-continuation.py"), "--run", attempt, str(log), str(pid_marker), str(exit_marker), birth], cwd=root, env=child_environment)
        continuations.append(child)
        status = child.wait()
        receipt = None
        if status == READINESS_TIMEOUT_STATUS:
            try:
                receipt_path = generated / attempt / "readiness-timeout.json"
                if receipt_path.stat().st_size <= 4096:
                    receipt = json.loads(receipt_path.read_text())
            except Exception:
                pass
        status = authenticated_status(status, receipt, owner.pid, birth, owner_log_identity)
        print(f"Hub continuation ended: {status}", flush=True)
        return status
    try:
        sys.exit(supervise_continuations(launch, owner_valid, time.monotonic))
    finally:
        for continuation in continuations:
            if continuation.poll() is None: continuation.terminate()
        if owner.poll() is None:
            os.killpg(owner.pid, signal.SIGTERM)
            try: owner.wait(timeout=15)
            except subprocess.TimeoutExpired:
                os.killpg(owner.pid, signal.SIGKILL)
                owner.wait()
