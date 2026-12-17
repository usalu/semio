"""🛡️ Verify a packed Draw draft against a pinned coordinator cut and preserve differences."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import json
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = sys.argv[1]
store = Path(sys.argv[2])
with ZipFile(generated / (name + ".zip")) as draft:
    manifest = json.loads(draft.read("stage.json"))
    bases = manifest["bases"]
    assert all("tree/" + path in draft.namelist() for path in bases)
    for path, digest in manifest.get("outputs", {}).items():
        assert sha256(draft.read("tree/" + path)).hexdigest() == digest, path

labels = [item.split("=", 1)[1] for item in sys.argv[3:] if item.startswith("--capture-label=")]
assert len(labels)<=1 and all(label.replace("-", "").isalnum() for label in labels)
inputs = [item for item in sys.argv[3:] if not item.startswith("--capture-label=")]
patches = [item for item in inputs if not item.startswith("--paths-file=")]
paths = {path for item in inputs if item.startswith("--paths-file=")
         for path in json.loads((ticket / item.split("=", 1)[1]).read_text())}
patch_paths = {line[6:] for patch in patches for line in (ticket / patch).read_text().splitlines() if line.startswith("--- a/")}
extra = (paths | patch_paths) - bases.keys()
scope = bases.keys() | extra
capture_name = name + ("-" + labels[0] if labels else "") + ("-dependencies" if inputs else "") + "-peer.zip"

codec = {}
snapshot_reader = (ticket / "compare-native-coordinator-cut.py").read_text().split("\nsnapshot, candidate, stage, output, held,", 1)[0]
exec(compile(snapshot_reader, "compare-native-coordinator-cut.py", "exec"), codec)
versions = sorted((store / "snapshots/g1-server").glob("*.json"))
snapshot = versions[-1]
before = snapshot.stat()
hlc, count, checkpoints, entries = codec["snapshot_entries"](snapshot, scope)
after = snapshot.stat()
assert (before.st_ino, before.st_size, before.st_mtime_ns) == (after.st_ino, after.st_size, after.st_mtime_ns)
heads = {}
for origin in sorted((store / "origins").iterdir()):
    head = origin / "head.json"
    if head.is_file():
        row = json.loads(head.read_bytes())
        heads[origin.name] = [row[k] for k in ("segment", "bytes", "events", "hlc")]

matches = []
consumed = 0
for origin, (last_segment, last_bytes, _, last_hlc) in heads.items():
    first = checkpoints.get(origin, {})
    first_segment, first_bytes = first.get("segment", 0), first.get("offset", first.get("bytes", 0))
    assert 0 <= first_segment <= last_segment, (origin, first, last_segment)
    if first_segment == last_segment:
        assert first_bytes <= last_bytes
        if first_bytes == last_bytes:
            continue
    for segment in range(first_segment, last_segment + 1):
        segment_path = store / "origins" / origin / "segments" / f"{segment:012}.jsonl"
        with segment_path.open("rb") as stream:
            start = first_bytes if segment == first_segment else 0
            end = last_bytes if segment == last_segment else segment_path.stat().st_size
            stream.seek(start)
            while stream.tell() < end:
                line = stream.readline(end - stream.tell())
                assert line.endswith(b"\n"), (origin, segment, stream.tell())
                row = json.loads(line)
                consumed += 1
                assert row["hlc"] <= last_hlc
                if row["path"] in scope:
                    matches.append(row)

effective = dict(entries)
for row in sorted(matches, key=lambda row: row["hlc"]):
    prior = effective.get(row["path"])
    if prior is None or prior["hlc"] < row["hlc"]:
        effective[row["path"]] = row

local = {}
diverged = {}
guard_failures = {}
saved = set()
with ZipFile(generated / capture_name, "x", ZIP_DEFLATED, compresslevel=3) as capture:
    for index, path in enumerate(sorted(scope)):
        current = effective.get(path, {})
        peer = current.get("sha256") if current.get("operation") == "put" else None
        if peer is not None and peer not in saved:
            data = (store / "blobs" / peer[:2] / peer).read_bytes()
            assert sha256(data).hexdigest() == peer and len(data) == current["bytes"], path
            capture.writestr("peer/" + peer, data)
            saved.add(peer)
        file = Path(path)
        data = file.read_bytes() if file.is_file() and not file.is_symlink() else None
        live = sha256(data).hexdigest() if data is not None else None
        local[path] = live
        if live != peer:
            diverged[path] = live
            if data is not None:
                capture.writestr(f"live/{index}", data)
        if path in bases and bases[path] != peer:
            guard_failures[path] = [bases[path], peer]
    report = dict(snapshot=hlc, entryCount=count, heads=heads, eventCount=consumed, matches=matches,
                  entries=entries, live=local, localDivergence=diverged, guardFailures=guard_failures,
                  effective=effective, supplemental=sorted(extra))
    capture.writestr("manifest.json", json.dumps(report, ensure_ascii=False))
print(json.dumps(dict(snapshot=hlc, origins=len(heads), events=consumed, scoped_events=len(matches),
                      guards=len(bases), supplemental=len(extra), local_divergence=len(diverged), changed_guards=guard_failures), ensure_ascii=False))
sys.exit(bool(guard_failures))
