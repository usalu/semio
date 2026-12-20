from pathlib import Path
import hashlib
import os
import re
import subprocess
import threading

root = Path(__file__).parent
note = (root / "📝️held-back-unlocated.md").read_text()
wanted = set(re.findall(r"\| `[^`]+` \| `([0-9a-f]{64})`", note))
objects = Path(".git/objects")
oids = []
for directory in objects.iterdir():
    if not directory.is_dir() or directory.is_symlink() or not re.fullmatch(r"[0-9a-f]{2}", directory.name):
        continue
    for entry in os.scandir(directory):
        if entry.is_file(follow_symlinks=False) and re.fullmatch(r"[0-9a-f]{38}", entry.name):
            oids.append(directory.name + entry.name)
oids.sort()
env = os.environ.copy()
env.update({"GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1", "GIT_TERMINAL_PROMPT": "0", "GIT_NO_REPLACE_OBJECTS": "1"})
child = subprocess.Popen(["git", "--no-optional-locks", "-c", "core.fsmonitor=false", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
def feed():
    try:
        for oid in oids:
            child.stdin.write((oid + "\n").encode("ascii"))
        child.stdin.close()
    except (BrokenPipeError, OSError):
        pass
writer = threading.Thread(target=feed, daemon=True)
writer.start()
found = []
missing = []
try:
    for index, expected in enumerate(oids, 1):
        header = child.stdout.readline()
        if not header:
            raise RuntimeError("batch output ended early")
        parts = header.rstrip(b"\n").split()
        if len(parts) == 2 and parts[1] == b"missing":
            missing.append(expected)
            continue
        if len(parts) != 3 or parts[0].decode("ascii") != expected:
            raise RuntimeError("unexpected batch header")
        kind, remaining = parts[1], int(parts[2])
        digest = hashlib.sha256()
        while remaining:
            data = child.stdout.read(min(1048576, remaining))
            if not data:
                raise RuntimeError("batch object ended early")
            remaining -= len(data)
            if kind == b"blob":
                digest.update(data)
        if child.stdout.read(1) != b"\n":
            raise RuntimeError("batch object delimiter missing")
        value = digest.hexdigest()
        if kind == b"blob" and value in wanted:
            found.append((value, expected))
            print("MATCH", value, expected, flush=True)
        if index % 512 == 0 or index == len(oids):
            print("checked", index, "of", len(oids), "matches", len(found), "missing", len(missing), flush=True)
    child.stdout.close()
    writer.join(timeout=10)
    status = child.wait(timeout=30)
    if status:
        raise RuntimeError("git cat-file exited " + str(status))
    print("complete", len(oids), "matches", len(found), "missing", len(missing), flush=True)
finally:
    if child.poll() is None:
        child.terminate()
        try:
            child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
