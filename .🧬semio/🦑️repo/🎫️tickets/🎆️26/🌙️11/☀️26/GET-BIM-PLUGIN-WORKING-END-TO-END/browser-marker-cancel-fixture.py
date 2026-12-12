"""🧪 Reproduce the ticket marker lifecycle under managed cancellation."""
import json
import os
import signal
from pathlib import Path
import subprocess
import sys
import time

HERE = Path(__file__).parent
MARKER = HERE / "🗑️generated" / "browser-marker-cancel-fixture.owner"

if sys.argv[1:] == ["child"]:
    if os.environ.get("SEMIO_FIXTURE_SLOW_CHILD") == "1":
        signal.signal(signal.SIGTERM, lambda *_: None)
        signal.signal(signal.SIGINT, lambda *_: None)
    if os.environ.get("SEMIO_FIXTURE_SLOW_CHILD") == "1":
        (MARKER.parent / "browser-marker-cancel-fixture.child").write_text(str(os.getpid()))
    print(json.dumps({"event": "child-started", "pid": os.getpid()}), flush=True)
    time.sleep(8 if os.environ.get("SEMIO_FIXTURE_SLOW_CHILD") == "1" else 30)
    raise SystemExit(0)

if sys.argv[1:] != ["guard"]:
    raise SystemExit(2)
MARKER.parent.mkdir(exist_ok=True)
fd = os.open(MARKER, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
identity = os.fstat(fd)
if os.environ.get("SEMIO_FIXTURE_TRACE_SIGNALS") == "1":
    def interrupted(number, _frame):
        print(json.dumps({"event": "signal", "number": number}), flush=True)
        raise SystemExit(128 + number)
    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
try:
    with os.fdopen(fd, "w") as marker:
        json.dump({"pid": os.getpid()}, marker)
    print(json.dumps({"event": "guard-started", "pid": os.getpid(), "inode": identity.st_ino}), flush=True)
    raise SystemExit(subprocess.call(["repo", "tools", "exec", "--light", "python", "--", str(Path(__file__)), "child"]))
finally:
    try:
        current = MARKER.stat()
        if (current.st_dev, current.st_ino) == (identity.st_dev, identity.st_ino):
            MARKER.unlink()
            child_file = MARKER.parent / "browser-marker-cancel-fixture.child"
            if child_file.exists():
                try:
                    os.kill(int(child_file.read_text()), 0)
                    print(json.dumps({"event": "marker-removed", "childAlive": True}), flush=True)
                except ProcessLookupError:
                    print(json.dumps({"event": "marker-removed", "childAlive": False}), flush=True)
    except FileNotFoundError:
        pass
