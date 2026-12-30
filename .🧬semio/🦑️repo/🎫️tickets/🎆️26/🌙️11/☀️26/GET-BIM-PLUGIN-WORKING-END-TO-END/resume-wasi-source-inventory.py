"""🔎 Records a bounded-memory inventory of relevant WASI source inputs."""

import hashlib
import json
import os
import pathlib
import sys

root = pathlib.Path(sys.argv[1]).resolve(strict=True)
output = pathlib.Path(sys.argv[2])
roots = ("🧰️framework", "✏️s", "🌎️hub")
omit = {".cache", ".git", "node_modules", "target", "🪞️mirror", ".venv"}
extensions = {".rs", ".toml", ".lock", ".wit", ".json", ".json5", ".wgsl", ".glsl", ".wat", ".yaml", ".yml"}
digest = hashlib.sha256()
count = total = 0

def capture(path):
    global count, total
    reference = path.relative_to(root).as_posix()
    before = path.stat(follow_symlinks=False)
    if path.is_symlink():
        payload = os.readlink(path).encode("utf-8")
        kind, size, checksum = "symlink", len(payload), hashlib.sha256(payload).hexdigest()
    else:
        with path.open("rb") as stream:
            checksum = hashlib.file_digest(stream, "sha256").hexdigest()
        kind, size = "file", before.st_size
    after = path.stat(follow_symlinks=False)
    if (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns) != (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns):
        raise RuntimeError(f"source changed while hashing {reference}")
    digest.update(json.dumps([reference, kind, size, checksum], ensure_ascii=False, separators=(",", ":")).encode())
    digest.update(b"\n")
    count += 1
    total += size

for path in sorted(root.glob("*")):
    if path.suffix in extensions and path.is_file():
        capture(path)
for source in roots:
    for folder, dirs, names in os.walk(root / source, followlinks=False):
        dirs[:] = sorted(d for d in dirs if d not in omit and not d.startswith("."))
        for name in sorted(names):
            path = pathlib.Path(folder) / name
            if path.suffix in extensions and path.is_file():
                capture(path)
report = {"scope": "bim-wasi-tree/v1", "root": str(root), "files": count, "bytes": total, "sha256": digest.hexdigest()}
output.write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report))
