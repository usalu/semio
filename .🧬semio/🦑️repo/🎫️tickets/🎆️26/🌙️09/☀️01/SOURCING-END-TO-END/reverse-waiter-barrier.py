from pathlib import Path
import hashlib
import os
import sys
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET / "🗑️generated"
CUSTODY = ROOT / "reverse-continuity-custody"
WAITER = ROOT / "wait-sourcing-after-hub.py"
DIGEST = "c2b8c6a0803595501aa8c0e512171e47605050f0d1919287076aea09543f8a98"
ARGS = ["80444", "sourcing-dev-after-driver-repair-2026-12-04-2355", "sourcing-dev-after-contained-retry-2026-12-05-0140", "93650", "93651", "93652"]


def main(coordinator):
    pid = os.getpid()
    custody = CUSTODY.stat()
    source = WAITER.read_bytes()
    if hashlib.sha256(source).hexdigest() != DIGEST:
        raise RuntimeError("Waiter implementation changed")
    with (CUSTODY / "ready").open("x") as ready:
        ready.write(f"{pid} {coordinator}\n")
        ready.flush()
        os.fsync(ready.fileno())
    print(f"Barrier ready {pid}", flush=True)
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        os.kill(coordinator, 0)
        current = CUSTODY.stat()
        if (current.st_dev, current.st_ino) != (custody.st_dev, custody.st_ino):
            raise RuntimeError("Waiter custody changed")
        release = CUSTODY / "release"
        if release.exists():
            if release.read_text() != f"{pid} {coordinator}\n" or hashlib.sha256(WAITER.read_bytes()).hexdigest() != DIGEST:
                raise RuntimeError("Waiter release is invalid")
            sys.argv = [str(WAITER), *ARGS]
            exec(compile(source, str(WAITER), "exec"), {"__name__": "__main__", "__file__": str(WAITER)})
            raise RuntimeError("Waiter returned unexpectedly")
        time.sleep(0.1)
    raise RuntimeError("Waiter release timed out")


if __name__ == "__main__":
    if len(sys.argv) != 2 or not sys.argv[1].isdigit():
        raise SystemExit("Expected coordinator PID")
    try:
        main(int(sys.argv[1]))
    except (OSError, RuntimeError, ValueError) as error:
        print(f"Barrier stopped: {type(error).__name__}: {error}", flush=True)
        raise SystemExit(1)
