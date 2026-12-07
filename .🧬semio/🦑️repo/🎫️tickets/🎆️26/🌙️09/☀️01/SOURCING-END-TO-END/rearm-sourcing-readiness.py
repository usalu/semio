"""🪟️ Rearms the exact live Sourcing acceptance only after its readiness window expires."""
from pathlib import Path
import json
import re
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
OUTPUT = TICKET / "🗑️generated"
READY_TIMEOUT = b"Supervised acceptance failed: Timed out waiting for supervised serving lease and HTTP readiness"

def identity(pid):
    row = subprocess.run(["ps", "-p", str(pid), "-o", "lstart="], capture_output=True, text=True)
    return row.stdout.strip() if row.returncode == 0 else None

def main(prefix_name, first_name, next_name, expected_supervisor, expected_root, cut):
    if not re.fullmatch(r"sourcing-dev-settled-[1-9][0-9]*", prefix_name) or any(
        not re.fullmatch(r"a-r[1-9][0-9]*", name) for name in (first_name, next_name)
    ) or not re.fullmatch(r"[a-f0-9]{64}", cut):
        raise ValueError("Exact supervised attempt required")
    prefix, first, next_attempt = (OUTPUT / name for name in (prefix_name, first_name, next_name))
    owner = json.loads(prefix.with_suffix(".launch.json").read_bytes())
    supervisor, root = owner["supervisor"], owner["root"]
    if (str(supervisor), str(root)) != (expected_supervisor, expected_root) or owner["sourceCutDigest"] != cut:
        raise ValueError("Exact supervised launcher required")
    parent = subprocess.check_output(["ps", "-p", str(root), "-o", "ppid="], text=True, timeout=5).strip()
    if parent != str(supervisor):
        raise ValueError("Exact supervised lineage required")
    original = identity(supervisor), identity(root)
    if not all(original):
        raise RuntimeError("Exact supervised launcher is absent")
    exit_file = prefix.with_suffix(".exit")
    deadline = time.monotonic() + 3 * 3600
    while time.monotonic() < deadline:
        if exit_file.exists() or (identity(supervisor), identity(root)) != original:
            raise RuntimeError("Exact supervised launcher retired")
        if (first / "browser.json").exists() or (first / "complete.json").exists():
            return 0
        marker = first / "failure.json"
        if marker.is_file():
            if json.loads(marker.read_bytes()) != {"stage": "readiness"}:
                return 0
            log = OUTPUT / ("acceptance-" + first.name + ".log")
            if not log.is_file():
                log = OUTPUT / (prefix.name + "-acceptance.log")
            with log.open("rb") as stream:
                stream.seek(max(0, log.stat().st_size - 32768))
                if READY_TIMEOUT in stream.read():
                    break
        time.sleep(10)
    else:
        raise TimeoutError("Original readiness watchdog did not report time expiry")
    if next_attempt.exists() or exit_file.exists() or (identity(supervisor), identity(root)) != original:
        raise RuntimeError("Exact readiness rearm no longer admissible")
    commands = {
        "acceptance-" + next_attempt.name: [str(TICKET / "supervised-launch.ts"), str(next_attempt), str(exit_file),
            str(supervisor), str(root), "a1f3bb0jk1n", "81747", "1796494085392",
            str(OUTPUT / "sourcing-dev-browser.json"), "--source-cut=" + cut],
        "undo-" + next_attempt.name: [str(TICKET / "arm-minimum-undo.ts"), next_attempt.name,
            "minimum-availability-undo-cf-" + next_attempt.name.removeprefix("a-r"), prefix.name],
    }
    for name, args in commands.items():
        with (OUTPUT / (name + ".log")).open("xb") as log:
            child = subprocess.Popen(["repo", "tools", "exec", "--light", "bun", "--", *args],
                stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        with (OUTPUT / (name + ".pid")).open("x") as receipt:
            receipt.write(f"{child.pid}\n")
    return 0

if __name__ == "__main__":
    raise SystemExit(main(*sys.argv[1:]))
