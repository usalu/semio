"""📦 Preserve guarded Draw stages and verify their exact coordinator bases."""

import hashlib
import json
from pathlib import Path
import sys
import zipfile


def digest(body):
    return hashlib.sha256(body).hexdigest()


def read_stable(path):
    before = path.stat()
    body = path.read_bytes()
    after = path.stat()
    identity = lambda info: (info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns)
    if path.is_symlink() or identity(before) != identity(after):
        raise ValueError(f"Unstable stage input {path}")
    return body


peer_path, output, *stages = sys.argv[1:]
with zipfile.ZipFile(peer_path) as peer_archive:
    peer = json.loads(peer_archive.read("manifest.json"))
cut = dict(peer["entries"])
for event in sorted(peer["matches"], key=lambda row: row["hlc"]):
    if event["path"] not in cut or event["hlc"] > cut[event["path"]]["hlc"]:
        cut[event["path"]] = event

blobs = {}
records = []
for name in stages:
    stage = Path(".cache") / name
    raw = read_stable(stage / "stage.json")
    manifest = json.loads(raw)
    manifest_digest = digest(raw)
    blobs[manifest_digest] = raw
    stage_sources = {}
    variants = {}
    for path, base in manifest["bases"].items():
        current = cut.get(path, {})
        peer_digest = current["sha256"] if current.get("operation") == "put" else None
        if path not in peer["live"] or base not in (peer_digest, peer["live"][path]):
            raise ValueError(f"Unobserved base for stage {name} and path {path}")
        if peer_digest != peer["live"][path]:
            variants[path] = dict(peer=peer_digest, local=peer["live"][path], matches="peer" if base == peer_digest else "local")
        body = read_stable(stage / "tree" / path)
        sha = digest(body)
        blobs[sha] = body
        stage_sources[path] = sha
    records.append(dict(name=name, manifest=manifest_digest, sha256=stage_sources, variants=variants))

with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as bundle:
    bundle.writestr("manifest.json", json.dumps(dict(stages=records, snapshot=peer["snapshot"], heads=peer["heads"], eventCount=peer["eventCount"]), ensure_ascii=False))
    for sha, body in sorted(blobs.items()):
        bundle.writestr("sha256/" + sha, body)

with zipfile.ZipFile(output) as bundle:
    assert not bundle.testzip()
    assert all(digest(bundle.read("sha256/" + sha)) == sha for sha in blobs)
print(json.dumps(dict(stages=len(records), blobs=len(blobs), heads=len(peer["heads"]), events=peer["eventCount"], variants=sum(len(row["variants"]) for row in records), sha256=digest(Path(output).read_bytes()))))
