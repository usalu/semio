"""📦 Compose the coordinator's source cut for the Draw range Store and receipt path."""

from hashlib import sha256
import json
from pathlib import Path
import sys
import zipfile


peer_file, *requested = sys.argv[1:]
with zipfile.ZipFile(peer_file) as archive:
    peer = json.loads(archive.read("manifest.json"))
cut = dict(peer["entries"])
for event in sorted(peer["matches"], key=lambda row: row["hlc"]):
    if event["path"] not in cut or event["hlc"] > cut[event["path"]]["hlc"]:
        cut[event["path"]] = event
stage = Path(requested[0] if requested else ".cache/drstack")
providers = requested[1:] if requested else ["drdelta", "drstore", "drpublish", "drproof", "rt1", "drqn"]
sources = {}
bases = {}
ignored = "🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts"
for key in providers:
    root = Path(".cache") / key
    manifest = json.loads((root / "stage.json").read_bytes())
    for path, digest in manifest["bases"].items():
        entry = cut.get(path, {})
        authority = entry["sha256"] if entry.get("operation") == "put" else None
        if key == "rt1" and path == ignored:
            if authority is not None or digest != peer["live"].get(path):
                raise ValueError(f"Local generated input changed {path}")
            continue
        if path not in peer["live"] or authority != digest:
            raise ValueError(f"Stale coordinator base for {key} {path}")
        payload = (root / "tree" / path).read_bytes()
        if path in sources and (sources[path] != payload or bases[path] != digest):
            raise ValueError(f"Unresolved staged overlap for {path}")
        bases[path], sources[path] = digest, payload
for path, payload in sources.items():
    where = stage / "tree" / path
    where.parent.mkdir(parents=True, exist_ok=True)
    with where.open("xb") as file:
        file.write(payload)
with (stage / "stage.json").open("x") as file:
    json.dump(dict(version=1, id="draw-range-store-coordinator-stack", lane="agent", title="Draw Range Store Coordinator Stack", bases=bases, deletes=[]), file, ensure_ascii=False, indent=2)
print(json.dumps(dict(stage=str(stage), paths=len(bases), bytes=sum(len(body) for body in sources.values()))))
