"""🔎 Compare staged Draw source guards to the captured coordinator paths."""

import hashlib
import json
import re
import zipfile
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
with zipfile.ZipFile(generated / "draw-mounted-editor-metadata-overlay-dec12.zip") as overlay:
    inventory = json.loads(overlay.read("manifest.json"))
    candidates = {name: facts["sha256"] for name, facts in inventory["files"].items()}
    guards = {}
    for path, facts in inventory["files"].items():
        with zipfile.ZipFile(generated / facts["sources"][-1]) as source:
            guards[path] = json.loads(source.read("stage.json"))["bases"][path]

checker = (ticket / "check-draw-editor-coherent-abi-dec12.py").read_text()
identities = re.findall(r'^    \("([^"]+)", "[a-f0-9]{64}"\),$', checker, re.MULTILINE)
identities.append("guarded-draw-driver-checkout-laws-r2-dec12")
for identity in identities:
    with zipfile.ZipFile(generated / f"{identity}.zip") as archive:
        for path, base in json.loads(archive.read("stage.json"))["bases"].items():
            guards[path] = base
            candidates[path] = hashlib.sha256(archive.read("tree/" + path)).hexdigest()

with zipfile.ZipFile(generated / "draw-editor-full-peer-dec12.zip") as capture:
    evidence = json.loads(capture.read("manifest.json"))
    heads = evidence["entries"].copy()
    for row in sorted(evidence["matches"], key=lambda item: item["hlc"]):
        heads[row["path"]] = row
    counts = dict(matching=0, already_present=0, divergent=0)
    findings = []
    for path, base in sorted(guards.items()):
        head = heads.get(path)
        digest = head.get("sha256") if head and head["operation"] == "put" else None
        if digest == base:
            counts["matching"] += 1
        elif digest == candidates[path]:
            counts["already_present"] += 1
        else:
            counts["divergent"] += 1
            findings.append(dict(path=path, expected=base, peer=digest, candidate=candidates[path],
                                 local=evidence["live"].get(path)))

print(json.dumps(dict(events=evidence["eventCount"], **counts, divergentPaths=findings), ensure_ascii=False))
