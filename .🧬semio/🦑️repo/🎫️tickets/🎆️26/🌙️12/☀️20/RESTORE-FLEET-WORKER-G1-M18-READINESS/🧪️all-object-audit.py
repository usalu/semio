from pathlib import Path
import hashlib
import os
import re
import subprocess
import time

root = Path(__file__).parent
note = (root / "📝️held-back-unlocated.md").read_text()
wanted = set(re.findall(r"\| `[^`]+` \| `([0-9a-f]{64})`", note))
env = os.environ.copy()
env.update({"GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1", "GIT_TERMINAL_PROMPT": "0", "GIT_NO_REPLACE_OBJECTS": "1"})
child = subprocess.Popen(["git", "--no-optional-locks", "-c", "core.fsmonitor=false", "cat-file", "--batch-all-objects", "--unordered", "--batch", "--filter=object:type=blob"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=None, env=env)
count = 0
size = 0
found = []
last = time.monotonic()
try:
    while True:
        header = child.stdout.readline()
        if not header:
            break
        parts = header.rstrip(b"\n").split()
        if len(parts) != 3 or parts[1] != b"blob":
            raise RuntimeError("unexpected batch header: " + repr(header[:100]))
        oid = parts[0].decode("ascii")
        remaining = int(parts[2])
        digest = hashlib.sha256()
        while remaining:
            data = child.stdout.read(min(1048576, remaining))
            if not data:
                raise RuntimeError("batch object ended early")
            remaining -= len(data)
            size += len(data)
            digest.update(data)
            if time.monotonic() - last >= 30:
                print("scanning", count, "blobs", size, "bytes", len(found), "matches", flush=True)
                last = time.monotonic()
        if child.stdout.read(1) != b"\n":
            raise RuntimeError("batch object delimiter missing")
        count += 1
        value = digest.hexdigest()
        if value in wanted:
            found.append((value, oid))
            wanted.remove(value)
            print("MATCH", value, oid, flush=True)
            if not wanted:
                break
        if count % 10000 == 0:
            print("checked", count, "blobs", size, "bytes", len(found), "matches", flush=True)
            last = time.monotonic()
    if wanted:
        status = child.wait(timeout=30)
        if status:
            raise RuntimeError("git cat-file exited " + str(status))
    print("complete", count, "blobs", size, "bytes", len(found), "matches", len(wanted), "unmatched", flush=True)
finally:
    if child.poll() is None:
        child.terminate()
        try:
            child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
