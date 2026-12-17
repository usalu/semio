from pathlib import Path
from hashlib import sha256
from urllib.parse import quote, unquote
from collections import defaultdict
from io import BytesIO
import argparse
import json
import mmap
import os
import tarfile
import tomllib

arguments = argparse.ArgumentParser()
arguments.add_argument('--custody', type=Path)
arguments.add_argument("--workspace", type=Path, default=Path("🧰️framework"))
options = arguments.parse_args()

workspace = options.workspace
store = Path("/Volumes/semio-store/v1")
manifest = tomllib.loads((workspace / "Cargo.toml").read_text())
members = {
    str(workspace / member / "Cargo.toml")
    for member in manifest["workspace"]["members"]
    if "*" not in member and not (workspace / member / "Cargo.toml").is_file()
}
prefixes = [member.removesuffix("📦️packages/🦀️rust/Cargo.toml") for member in sorted(members)]
latest = {}
deleted = set()
gaps = {}
selected = {}
custody = {}
origin_heads = {}

def register(path, event, source):
    if not any(path.startswith(prefix) for prefix in prefixes):
        return
    if "hlc" not in event:
        return
    previous = latest.get(path)
    if previous is None or previous[0]["hlc"] < event["hlc"]:
        latest[path] = (event, source)
    elif previous[0]["hlc"] == event["hlc"] and any(previous[0].get(key) != event.get(key) for key in ("operation", "sha256", "bytes")):
        raise ValueError(f"inconsistent authority for {path}")

origins = store / "origins"
snapshot = max((store / "snapshots/g1-server").glob("*.json"))
with snapshot.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
    for prefix in prefixes:
        needle = ('"' + quote(prefix, safe="/")).encode()
        cursor = data.find(needle)
        while cursor >= 0:
            end = data.find(b'":{', cursor)
            stop = data.find(b'}', end)
            if min(end, stop) < 0:
                raise ValueError("incomplete coordinator snapshot entry")
            path = unquote(data[cursor + 1:end].decode())
            event = json.loads(data[end + 2:stop + 1])
            register(path, event, snapshot.name)
            cursor = data.find(needle, stop + 1)
print("Coordinator snapshot", snapshot.name, "entries", len(latest), flush=True)

for origin in sorted(p for p in origins.iterdir() if p.is_dir() and p.name.startswith("g1-")):
    head_file = origin / "head.json"
    if not head_file.is_file():
        continue
    captured = head_file.read_bytes()
    origin_heads[origin.name] = sha256(captured).hexdigest()
    head = json.loads(captured)
    missing = []
    observed = tracked = 0
    existing = sorted((origin / "segments").glob("*.jsonl"), reverse=True)
    for segment in existing[:16]:
        if not segment.stem.isdecimal() or int(segment.stem) > head["segment"]:
            continue
        body = segment.read_bytes()
        if int(segment.stem) == head["segment"]:
            if len(body) < head["bytes"]:
                missing.append(segment.name)
                continue
            body = body[:head["bytes"]]
        observed += 1
        for line in body.splitlines():
            if not line.strip():
                continue
            try:
                event = json.loads(line)
            except ValueError:
                missing.append(segment.name + ": invalid row")
                continue
            if isinstance(event, dict):
                path = event.get("path", "")
                if any(path.startswith(prefix) for prefix in prefixes):
                    register(path, event, str(segment.relative_to(origins)))
                    tracked += 1
    if not observed or head_file.read_bytes() != captured:
        missing.append("published head unverified")
    print("Origin", origin.name, "visible segments", observed, "scope events", tracked, "exceptions", sorted(set(missing)), flush=True)

groups = defaultdict(list)
for path, (event, origin) in sorted(latest.items()):
    prefix = next(p for p in prefixes if path.startswith(p))
    if event.get("operation") == "delete":
        deleted.add(path)
        continue
    digest = event.get("sha256", "")
    if len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
        raise ValueError(f"invalid digest for {path}")
    blob = store / "blobs" / digest[:2] / digest
    if not blob.is_file():
        gaps[path] = "blob absent"
        continue
    body = blob.read_bytes()
    if sha256(body).hexdigest() != digest or len(body) != event["bytes"]:
        raise ValueError(f"blob digest or length changed for {path}")
    live = Path(path)
    if live.is_file() and sha256(live.read_bytes()).hexdigest() != digest:
        gaps[path] = "divergent live source"
        custody["live/" + path] = live.read_bytes()
        custody["peer/" + path] = body
        continue
    groups[prefix].append(path)
    selected[path] = (digest, origin)
    custody["peer/" + path] = body

for prefix in prefixes:
    required = prefix + "📦️packages/🦀️rust/Cargo.toml"
    print("Package", prefix, "manifest", selected.get(required, "unresolved"), "verified files", len(groups[prefix]), flush=True)
print("Scoped delete records", len(deleted), "unresolved blob or divergent path count", len(gaps))
for path, reason in sorted(gaps.items()):
    print(reason, path)

if options.custody:
    destination = options.custody.resolve()
    private_root = (Path.home() / ".local/share/semio/source-recovery").resolve()
    if destination.parent != private_root or not destination.name.endswith(".tgz"):
        raise ValueError("custody archive must stay in the private recovery directory")
    private_root.mkdir(parents=True, exist_ok=True)
    evidence = {
        "snapshot": snapshot.name,
        "heads": origin_heads,
        "destinations": {path: {"event": event, "source": origin} for path, (event, origin) in latest.items()},
        "members": sorted(members),
        "gaps": gaps,
        "sha256": {path: sha256(body).hexdigest() for path, body in custody.items()},
    }
    custody["EVIDENCE.json"] = json.dumps(evidence, ensure_ascii=False, indent=2).encode()
    with destination.open("xb") as stream:
        os.fchmod(stream.fileno(), 0o600)
        with tarfile.open(fileobj=stream, mode="w:gz") as archive:
            for path, body in sorted(custody.items()):
                entry = tarfile.TarInfo(path)
                entry.size = len(body)
                entry.mode = 0o600
                archive.addfile(entry, BytesIO(body))
    with tarfile.open(destination, mode="r:gz") as archive:
        assert set(archive.getnames()) == set(custody)
        for path, body in custody.items():
            assert archive.extractfile(path).read() == body
    print("Private custody", destination.name, "entries", len(custody), "sha256", sha256(destination.read_bytes()).hexdigest())
