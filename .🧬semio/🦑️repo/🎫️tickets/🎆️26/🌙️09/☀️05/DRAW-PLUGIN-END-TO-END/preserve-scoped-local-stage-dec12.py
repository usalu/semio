"""📦 Preserve stable local and guarded staged variants of matched journal paths."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile

root = Path.cwd()
report, output = map(Path, sys.argv[1:])
rows = json.loads(report.read_text())["result"]
paths = sorted({event["path"] for row in rows for event in row["matches"]})
if len(paths) != 18:
    raise ValueError(f"Expected 18 distinct paths, got {len(paths)}")

def capture(path):
    if path.is_symlink():
        raise ValueError(f"Refuse symlink {path}")
    try:
        a = path.stat()
    except FileNotFoundError:
        if path.exists() or path.is_symlink():
            raise ValueError(f"Path changed during absence check: {path}")
        return None
    if not path.is_file():
        raise ValueError(f"Not a regular file: {path}")
    first = path.read_bytes()
    b = path.stat()
    second = path.read_bytes()
    c = path.stat()
    identity = lambda s: (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns, s.st_ctime_ns)
    if identity(a) != identity(b) or identity(b) != identity(c) or first != second or len(first) != a.st_size:
        raise ValueError(f"Path changed during read: {path}")
    return first

stages = []
for manifest in sorted((root / ".cache").glob("*/stage.json")):
    raw = capture(manifest)
    if raw is None:
        raise ValueError(f"Stage manifest disappeared: {manifest}")
    data = json.loads(raw)
    touched = set(data.get("bases", {})) | set(data.get("deletes", []))
    if touched.intersection(paths):
        stages.append((manifest.parent, data, raw))

records, contents = [], {}
def add(kind, path, source, **metadata):
    raw = capture(source)
    if raw is None:
        records.append(dict(kind=kind, path=path, state="missing", **metadata))
        return
    digest = hashlib.sha256(raw).hexdigest()
    if digest in contents and contents[digest] != raw:
        raise ValueError("Digest collision")
    contents[digest] = raw
    records.append(dict(kind=kind, path=path, state="file", sha256=digest, bytes=len(raw), **metadata))

for path in paths:
    add("live", path, root / path)
for stage, data, raw in stages:
    digest = hashlib.sha256(raw).hexdigest()
    contents[digest] = raw
    records.append(dict(kind="stage-manifest", path=str(stage.relative_to(root) / "stage.json"), state="file", sha256=digest, bytes=len(raw)))
    for path in paths:
        if path not in data.get("bases", {}) and path not in data.get("deletes", []):
            continue
        state = "deleted" if path in data.get("deletes", []) else "present"
        source = stage / "tree" / path
        if state == "deleted":
            if capture(source) is not None:
                raise ValueError(f"Deleted staged path also exists: {source}")
            records.append(dict(kind="stage", stage=stage.name, path=path, state="deleted", base=data.get("bases", {}).get(path)))
        else:
            add("stage", path, source, stage=stage.name, base=data["bases"][path])

for stage, _, raw in stages:
    if capture(stage / "stage.json") != raw:
        raise ValueError(f"Stage manifest changed during capture: {stage}")
manifest = {"version": 1, "journal": str(report), "paths": paths, "records": records}
with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED, compresslevel=3) as archive:
    for digest, raw in contents.items():
        archive.writestr("sha256/" + digest, raw)
    archive.writestr("manifest.json", json.dumps(manifest, ensure_ascii=False, indent=2))
with zipfile.ZipFile(output) as archive:
    for digest in contents:
        if hashlib.sha256(archive.read("sha256/" + digest)).hexdigest() != digest:
            raise ValueError(f"Archive verification failed: {digest}")
    if json.loads(archive.read("manifest.json")) != manifest:
        raise ValueError("Archive manifest differs")
print(json.dumps({"paths": len(paths), "stages": len(stages), "records": len(records), "files": sum(x["state"] == "file" for x in records), "missing": sum(x["state"] == "missing" for x in records), "deleted": sum(x["state"] == "deleted" for x in records), "unique": len(contents), "bytes": sum(map(len, contents.values())), "archiveSha256": hashlib.sha256(output.read_bytes()).hexdigest()}))
