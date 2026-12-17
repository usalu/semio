"""🧾 Define and compare the current guards for the composed Editor gesture frame."""
from hashlib import sha256
import json
from pathlib import Path
import sys
from zipfile import ZipFile

generated=Path(__file__).parent/"🗑️generated"
source=generated/"draw-browser-point-editing-selection-dec13.json"
joint=generated/"draw-editor-paired-gesture-frame-dec13.zip"
seam=generated/"editor-verified-lane-seam-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="98fba522e1741fff1471bb8ca99d7e7344b208737cae2e80131d0633061f147f"
prior=json.loads(source.read_text())
paths={row["path"]:row["base"] for row in prior["selected_stages"]}
paths.update((row["path"],row["sha256"]) for row in prior["captured_peer_prerequisites"])
for file in (joint,seam):
    with ZipFile(file) as archive:
        manifest=json.loads(archive.read("stage.json"))
        bases=manifest.get("bases") or {manifest["path"]:manifest["sourceSha256"]}
        for path,guard in bases.items():
            assert path not in paths or paths[path]==guard,path
            paths[path]=guard
handoff=generated/"editor-frame-handoff-stage-dec13.zip"
with ZipFile(handoff) as archive:
    manifest=json.loads(archive.read("stage.json"))
    base=manifest["baseSha256"]
    assert sha256(archive.read("surface-views.tsx")).hexdigest()==manifest["candidateSha256"]
with ZipFile(generated/"editor-split-lanes-peer-dec13.zip") as archive:
    observed=json.loads(archive.read("manifest.json"))
    heads=dict(observed["entries"])
    heads.update((row["path"],row) for row in sorted(observed["matches"],key=lambda row:row["hlc"]))
    path,=(path for path,row in heads.items() if row.get("sha256")==base)
assert path not in paths
paths[path]=base
with ZipFile(generated/"draw-editor-retained-frame-peer-dec13.zip") as archive:
    composed=json.loads(archive.read("stage.json"))
    for path,guard in composed["bases"].items():
        assert path not in paths or paths[path]==guard
        paths[path]=guard
scope=generated/"draw-editor-retained-frame-peer-scope-dec13.json"
previous=json.loads((generated/"draw-browser-point-editing-guard-scope-dec13.json").read_text())
scope.write_text(json.dumps({"snapshot":previous["snapshot"],"paths":sorted(paths)},ensure_ascii=False))
if sys.argv[1:]==["--verify"]:
    capture=generated/"draw-editor-retained-frame-peer-capture-dec13.zip"
    with ZipFile(capture) as archive:
        evidence=json.loads(archive.read("manifest.json"))
        current=dict(evidence["entries"])
        current.update((row["path"],row) for row in sorted(evidence["matches"],key=lambda row:row["hlc"]))
        mismatches=[]
        for path,expected in sorted(paths.items()):
            row=current.get(path,{})
            observed=row.get("sha256") if row.get("operation")=="put" else None
            if observed!=expected:
                mismatches.append({"path":path,"expected":expected,"actual":observed})
            elif observed:
                assert sha256(archive.read("peer/"+observed)).hexdigest()==expected
    print(json.dumps({"paths":len(paths),"events":evidence["eventCount"],"mismatches":mismatches,
                      "capture":sha256(capture.read_bytes()).hexdigest()},ensure_ascii=False))
    assert not mismatches
else:
    assert not sys.argv[1:]
    print(f"{len(paths)} scoped peer guards and prerequisites")
