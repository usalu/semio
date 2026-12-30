"""🎫️ Runs a build script through the capacity queue at top priority; after a wait, natively with two jobs while memory allows; a run the memory guard ends goes back to the queue.
queue-or-native.py <status file> <grant MB> <queue seconds> <available MB needed natively> -- <script> [args]"""
import os, re, signal, subprocess, sys, time
from pathlib import Path

ROOT = "/Users/ueli/Documents/semio"


def available_mb():
    text = subprocess.run(["vm_stat"], capture_output=True, text=True).stdout
    page = int(re.search(r"page size of (\d+)", text).group(1))
    return sum(int(n) for n in re.findall(r"Pages (?:free|inactive|speculative|purgeable):\s+(\d+)", text)) * page // 1048576


def repo(*arguments):
    try:
        return subprocess.run(["repo", *arguments], cwd=ROOT, capture_output=True, text=True, timeout=120).stdout
    except (subprocess.TimeoutExpired, OSError):
        return ""


def prioritize(grant):
    for found in re.finditer(rf"waiting (\S+) command: wants 1 job\(s\), {grant} MB", repo("capacity", "status")):
        repo("scheduler", "prioritize", found.group(1), "--priority=top")
    for found in re.finditer(rf"(capacity run#[0-9a-f]{{64}}) \[124c177e[^\]]*\] {grant} MB", repo("scheduler", "status")):
        repo("scheduler", "prioritize", found.group(1), "--priority=top")


def main():
    status, grant, wait, need, command = Path(sys.argv[1]), sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[6:]
    started_marker = status.with_suffix(".started")
    wrapped = ["/bin/bash", "-c", 'touch "$0"; exec "$@"', str(started_marker), *command]
    environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}
    native = True
    for attempt in range(1, 40):
        started_marker.unlink(missing_ok=True)
        before = status.read_text() if status.exists() else ""
        queued = subprocess.Popen(["repo", "capacity", "run", f"--memory={grant}", "--cpu=4", "--", *wrapped], cwd=ROOT, env={**environment, "J": "4"}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        since = time.time()
        while queued.poll() is None and not started_marker.exists() and time.time() - since < wait:
            time.sleep(15)
            prioritize(grant)
        if started_marker.exists():
            print(f"admitted by the queue after {int(time.time() - since)}s", flush=True)
            queued.wait()
            route = "queue"
        else:
            if queued.poll() is None:
                os.killpg(queued.pid, signal.SIGTERM)
                queued.wait()
            if not native or available_mb() < need:
                print(f"not admitted in {wait}s, {available_mb()} MB available, attempt {attempt} queues again", flush=True)
                continue
            print(f"not admitted in {wait}s, native -j 2 with {available_mb()} MB available", flush=True)
            subprocess.run(command, cwd=ROOT, env={**environment, "J": "2"}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            route = "native"
        added = (status.read_text() if status.exists() else "")[len(before):]
        code = re.search(r"exit (\d+)", added)
        if code and int(code.group(1)) not in (130, 137, 143):
            print(f"{route}: {added.strip()}", flush=True)
            return int(code.group(1))
        if code and int(code.group(1)) in (137, 143):
            print(f"{route}: ended by the memory guard ({added.strip()}); not repeating, read repo capacity status", flush=True)
            return 75
        native = native and route != "native"
        print(f"{route}: ended without a result ({added.strip()}), attempt {attempt} repeats", flush=True)
        time.sleep(30)
    return 75


if __name__ == "__main__":
    sys.exit(main())
