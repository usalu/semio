"""🎯 Restore the funded host request API required by the staged retained commands."""

import difflib
import hashlib
import json
import sys
import zipfile
from pathlib import Path


def digest(body):
    return hashlib.sha256(body).hexdigest()


root = Path(sys.argv[1]) / "🗑️generated"
bodies = {}
bases = {}
with zipfile.ZipFile(root / "draw-retained-host-current-dec12.zip") as capture:
    manifest = json.loads(capture.read("manifest.json"))
    authoritative = manifest["entries"].copy()
    for change in sorted(manifest["matches"], key=lambda row: row["hlc"]):
        authoritative[change["path"]] = change
    for i, (path, fingerprint) in enumerate(manifest["live"].items()):
        entry = authoritative.get(path)
        base = entry["sha256"] if entry and entry["operation"] == "put" else None
        local = capture.read(f"live/{i}")
        assert digest(local) == fingerprint and fingerprint != base
        if entry:
            assert entry["operation"] == "put" and digest(capture.read("peer/" + base)) == base
        bases[path] = base
        bodies[path] = local
        if path.endswith("🌐host/🦀️.rs") or "/🧪️tests/" in path:
            peer = capture.read("peer/" + base)
            changes = difflib.SequenceMatcher(a=peer.splitlines(),b=local.splitlines(),autojunk=False).get_opcodes()
            assert all(change[0] in ("equal", "insert") for change in changes), path
assert len(bases) == 5
requests = next(path for path in bodies if path.endswith("🌐host/📮️requests/🦀️.rs"))
assert bases[requests] == "979de75bc85c50a903ce321f2873dbf2016c521129a3a4cb7fabf0d33f4d1463"
assert digest(bodies[requests]) == "4d192e70eed4aabedcc5e2d33279c5d985e75933b23461c533a1d46f678cdfed"
with zipfile.ZipFile(root / "draw-mounted-integration-dec12.zip") as mounted:
    older = mounted.read("tree/" + requests)
start = older.index(b"pub trait ActivationOwner")
finish = older.index(b"\n}\n", older.index(b"impl ActivationLease", start)) + 3
assert older[start:finish] in bodies[requests]
manifest = {"version":1,"id":"draw-retained-host-abi-dec12","lane":"agent",
            "title":"Reconcile Funded Host Requests and Activation","bases":bases,"deletes":[]}
dest = root / "draw-retained-host-abi-dec12.zip"
with zipfile.ZipFile(dest, "x", zipfile.ZIP_DEFLATED) as stage:
    for name, body in {"stage.json": json.dumps(manifest, ensure_ascii=False).encode(),
                       **{"tree/" + name: body for name, body in bodies.items()}}.items():
        stage.writestr(zipfile.ZipInfo(name), body, compress_type=zipfile.ZIP_DEFLATED)
print(json.dumps({"paths":len(bases),"eventCount":manifest.get("eventCount"),"sha256":digest(dest.read_bytes())}))
