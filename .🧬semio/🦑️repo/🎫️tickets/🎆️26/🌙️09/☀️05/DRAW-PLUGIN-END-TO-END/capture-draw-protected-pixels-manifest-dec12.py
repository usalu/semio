"""🔎 Verify scoped live and coordinator paths against a snapshot and captured journal heads."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


ticket = Path(__file__).parent
scope_file, output = map(Path, sys.argv[1:])
scope = json.loads(scope_file.read_text())
paths = set(scope["paths"])
store = Path("/Volumes/semio-store/v1")
inventory = ticket / "compare-current-coordinator-dec12.py"
reader = {}
definitions = inventory.read_text().split("\n\nimport zipfile\n", 1)[0]
exec(compile(definitions, str(inventory), "exec"), reader)
snapshot = store / "snapshots/g1-server" / (scope["snapshot"] + ".json")
before = snapshot.stat()
hlc, count, starts, entries = reader["snapshot_entries"](snapshot, paths)
after = snapshot.stat()
assert (before.st_ino, before.st_size, before.st_mtime_ns) == (after.st_ino, after.st_size, after.st_mtime_ns)
heads = {}
for path in (store / "heads").iterdir():
    name = path.name.split("_")
    if len(name) != 5 or name[0] not in starts:
        continue
    origin, segment, extent, events, stamp = name
    row = int(segment), int(extent), int(events), stamp
    if row > heads.get(origin, ()):
        heads[origin] = row
assert set(heads) == set(starts), set(starts) - set(heads)
matched = []
total = 0
for origin, head in heads.items():
    first = starts[origin]
    assert (first["segment"], first["bytes"]) <= head[:2]
    for segment in range(first["segment"], head[0] + 1):
        start = first["bytes"] if segment == first["segment"] else 0
        terminal = segment == head[0]
        if terminal and start == head[1]:
            continue
        path = store / "origins" / origin / "segments" / f"{segment:012d}.jsonl"
        with path.open("rb") as stream:
            extent = head[1] if terminal else path.stat().st_size
            assert extent >= start
            stream.seek(start)
            data = stream.read(extent - start)
        assert len(data) == extent - start and (not data or data.endswith(b"\n")), (origin, segment)
        for line in data.splitlines():
            event = json.loads(line)
            total += 1
            if event["path"] in paths:
                matched.append(event)
live = {}
denied = []
for path in sorted(paths):
    try:
        live[path] = reader["digest"](Path(path))
    except PermissionError:
        live[path] = None
        denied.append(path)

with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as archive:
    for index, (path, digest) in enumerate(live.items()):
        if digest is not None:
            data = Path(path).read_bytes()
            assert hashlib.sha256(data).hexdigest() == digest
            archive.writestr(f"live/{index}", data)
    seen = set()
    for entry in [*entries.values(), *matched]:
        if entry["operation"] != "put":
            continue
        digest = entry["sha256"]
        if digest in seen:
            continue
        seen.add(digest)
        data = (store / "blobs" / digest[:2] / digest).read_bytes()
        assert len(data) == entry["bytes"] and hashlib.sha256(data).hexdigest() == digest
        archive.writestr(f"peer/{digest}", data)
    manifest = dict(snapshot=hlc, entryCount=count, heads=heads, eventCount=total, matches=matched, entries=entries, live=live, unavailable=denied)
    archive.writestr("manifest.json", json.dumps(manifest, ensure_ascii=False))
with zipfile.ZipFile(output) as archive:
    assert archive.testzip() is None
print(json.dumps({ key: manifest[key] for key in ("snapshot", "entryCount", "eventCount", "matches", "entries", "live") }, ensure_ascii=False))
