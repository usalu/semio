"""🎫️ Starts a light step under a capacity grant; without a grant after three minutes, ungranted once the memory guard is calm with 4.8 GB available.
queue-or-calm.py <grant MB> <started marker> -- <script>"""
import os, re, signal, subprocess, sys, time
from pathlib import Path

ROOT = "/Users/ueli/Documents/semio"
ENV = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}


def status():
    try:
        return subprocess.run(["repo", "capacity", "status"], cwd=ROOT, capture_output=True, text=True, timeout=90).stdout
    except subprocess.TimeoutExpired:
        return ""


def main():
    grant, marker, script = sys.argv[1], Path(sys.argv[2]), sys.argv[4]
    marker.unlink(missing_ok=True)
    queued = subprocess.Popen(["repo", "capacity", "run", f"--memory={grant}", "--cpu=3", "--", script], cwd=ROOT, env=ENV, start_new_session=True)
    since = time.time()
    while queued.poll() is None and not marker.exists() and time.time() - since < 180:
        time.sleep(10)
        for found in re.finditer(rf"waiting (\S+) command: wants 1 job\(s\), {grant} MB", status()):
            subprocess.run(["repo", "scheduler", "prioritize", found.group(1), "--priority=top"], cwd=ROOT, capture_output=True)
    if marker.exists():
        print(f"admitted by the queue after {int(time.time() - since)}s", flush=True)
        return queued.wait()
    if queued.poll() is None:
        os.killpg(queued.pid, signal.SIGTERM)
        queued.wait()
    while True:
        found = re.search(r"^Memory guard: (\w+) .*?available (\d+) of", status(), re.M)
        if found and found.group(1) == "calm" and int(found.group(2)) >= 4800:
            print(f"no grant in 180s; started with the guard calm and {found.group(2)} MB available", flush=True)
            return subprocess.run([script], cwd=ROOT, env=ENV).returncode
        time.sleep(15)


if __name__ == "__main__":
    sys.exit(main())
