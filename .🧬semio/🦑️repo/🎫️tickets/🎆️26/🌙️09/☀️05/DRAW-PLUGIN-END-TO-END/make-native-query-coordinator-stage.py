"""🧩 Compose reviewed native query changes over exact preserved coordinator source."""

from difflib import SequenceMatcher
from hashlib import sha256
import json
from pathlib import Path
import sys
import zipfile


def digest(body):
    return sha256(body).hexdigest()


def edits(base, updated):
    return [(a, b, updated[c:d]) for group, a, b, c, d in SequenceMatcher(None, base, updated, autojunk=False).get_opcodes() if group != "equal"]


def compose(base, local, peer, path):
    shared = base.splitlines(keepends=True)
    mine = edits(shared, local.splitlines(keepends=True))
    theirs = edits(shared, peer.splitlines(keepends=True))
    for start, end, _ in mine:
        for first, last, _ in theirs:
            if max(start, first) < min(end, last) or (start == end and first <= start <= last) or (first == last and start <= first <= end):
                raise ValueError(f"Overlapping source updates at {path}, lines {start+1} and {first+1}")
    combined = shared.copy()
    for start, end, replacement in sorted(mine+theirs, key=lambda row: row[0], reverse=True):
        combined[start:end] = replacement
    return b"".join(combined)


peer_zip, = sys.argv[1:]
stages = [Path(".cache/drqr"), Path(".cache/drqp")]
output = Path(".cache/drqn")
bases, bodies, composed = {}, {}, []
with zipfile.ZipFile(peer_zip) as archive:
    manifest = json.loads(archive.read("manifest.json"))
    entries = dict(manifest["entries"])
    for row in sorted(manifest["matches"], key=lambda item: item["hlc"]):
        if row["path"] not in entries or row["hlc"] > entries[row["path"]]["hlc"]:
            entries[row["path"]] = row
    live_indices = {path: position for position, path in enumerate(manifest["live"])}
    for stage in stages:
        for path, base in json.loads((stage / "stage.json").read_bytes())["bases"].items():
            if path in bases or manifest["live"].get(path) != base:
                raise ValueError(f"Missing exact base {path}")
            entry = entries[path]
            if entry["operation"] != "put":
                raise ValueError(f"Coordinator no longer has {path}")
            peer_sha = entry["sha256"]
            source = (stage / "tree" / path).read_bytes()
            if peer_sha != base:
                local_base = archive.read(f"live/{live_indices[path]}")
                peer_source = archive.read("peer/" + peer_sha)
                if digest(local_base) != base or digest(peer_source) != peer_sha:
                    raise ValueError(f"Source digest mismatch for {path}")
                source = compose(local_base, source, peer_source, path)
                composed.append(path)
            bases[path], bodies[path] = peer_sha, source
for path, source in bodies.items():
    destination = output / "tree" / path
    destination.parent.mkdir(parents=True, exist_ok=True)
    with destination.open("xb") as file:
        file.write(source)
with (output / "stage.json").open("x") as file:
    json.dump(dict(version=1, id="native-query-reply-coordinator", lane="agent", title="Native Query Reply on Coordinator Sources", bases=bases, deletes=[]), file, ensure_ascii=False, indent=2)
print(json.dumps(dict(stage=str(output), paths=len(bases), composed=len(composed))))
