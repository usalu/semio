"""🧮️ Independently compute the exact semio Git inventory using streaming Git."""
import hashlib
import json
import subprocess
import sys
import time

root = sys.argv[1]
exclusions = {".git", ".🧬semio", ".cache", ".r", ".nx", "node_modules", "target", "dist", "build", "coverage", ".venv", "__pycache__"}
started = time.monotonic()
rows = set()
pending = b""
raw_bytes = 0
with subprocess.Popen(
    ["git", "-c", "core.fsmonitor=false", "ls-files", "-co", "--exclude-standard", "-z"],
    cwd=root, stdout=subprocess.PIPE,
) as child:
    for block in iter(lambda: child.stdout.read(65536), b""):
        raw_bytes += len(block)
        *paths, pending = (pending + block).split(b"\0")
        for path in paths:
            name = path.decode("utf8", errors="replace")
            if name and exclusions.isdisjoint(name.split("/")):
                rows.add(name)
    if child.wait() or pending:
        raise SystemExit("incomplete Git inventory")
deleted = subprocess.check_output(["git", "-c", "core.fsmonitor=false", "ls-files", "-d", "-z"], cwd=root)
rows.difference_update(path.decode("utf8", errors="replace") for path in deleted.split(b"\0") if path)
digest = hashlib.sha256()
for row in sorted(rows, key=lambda x: x.encode("utf-16-be")):
    digest.update(row.encode("utf8") + b"\0")
print(json.dumps(dict(paths=len(rows), sha256=digest.hexdigest(), raw_bytes=raw_bytes, milliseconds=round((time.monotonic()-started)*1000))))
