from pathlib import Path
import hashlib
import os
import re
import subprocess
import threading

root = Path(__file__).parent
note = (root / "📝️held-back-unlocated.md").read_text()
wanted = set(re.findall(r"\| `[^`]+` \| `([0-9a-f]{64})`", note))
packs = Path(".git/objects/pack")
oids = []
for pack in sorted(packs.glob("*.pack")):
    if pack.stat().st_size > 100_000_000:
        continue
    index = pack.with_suffix(".idx")
    with index.open("rb") as source:
        result = subprocess.run(["git", "--no-optional-locks", "show-index"], stdin=source, capture_output=True, timeout=60)
    if result.returncode:
        raise RuntimeError("could not read " + str(index))
    for line in result.stdout.splitlines():
        fields = line.split()
        if len(fields) >= 2 and re.fullmatch(rb"[0-9a-f]{40}", fields[1]):
            oids.append(fields[1].decode("ascii"))
    print("indexed", pack.name, "objects", len(result.stdout.splitlines()), flush=True)
oids = sorted(set(oids))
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
