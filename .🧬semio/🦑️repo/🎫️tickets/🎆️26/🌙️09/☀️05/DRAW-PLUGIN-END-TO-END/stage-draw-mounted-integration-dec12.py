"""📦 Combine the verified Draw mounted scene, activation and surface stages."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


def sha(body):
    return hashlib.sha256(body).hexdigest()


root = Path(sys.argv[1]) / "🗑️generated"
inputs = {
    "draw-mounted-scene-closure-dec12.zip": "097118930ade6b16a7405443f71bc338802fa34a8729fb852b772105bf52555e",
    "draw-mounted-activation-custody-dec12.zip": "93485b4b8e6986da01e7cd2916d7ec8d760c8ec1fabe74a7a21c2f2d7778dd93",
    "draw-mounted-surface-callers-dec12.zip": "e3b24b75b42bc665b63d5edefe341b42c0efe67ffccc4e16b6e6250820f3f9c2",
}
bodies = {}
bases = {}
with zipfile.ZipFile(root / "draw-mounted-integration-current-dec12.zip") as capture:
    manifest = json.loads(capture.read("manifest.json"))
    authoritative = manifest["entries"].copy()
    for change in sorted(manifest["matches"], key=lambda row: row["hlc"]):
        authoritative[change["path"]] = change
    for name, fingerprint in inputs.items():
        path = root / name
        assert sha(path.read_bytes()) == fingerprint
        with zipfile.ZipFile(path) as a:
            stage = json.loads(a.read("stage.json"))
            for name, base in stage["bases"].items():
                assert name not in bases and name in manifest["live"], name
                row = authoritative.get(name)
                if base is None:
                    assert row is None, name
                else:
                    assert row["operation"] == "put" and row["sha256"] == base, name
                    content = capture.read("peer/" + base)
                    assert len(content) == row["bytes"] and sha(content) == base
                bases[name] = base
                bodies["tree/" + name] = a.read("tree/" + name)
assert set(bases) == set(manifest["live"]) and len(bases) == 42
stage = {"version":1,"id":"draw-mounted-integration-dec12","lane":"agent",
         "title":"Compose Draw Mounted Scene Activation and Surfaces","bases":bases,"deletes":[]}
result = root / "draw-mounted-integration-dec12.zip"
bodies["stage.json"] = json.dumps(stage, ensure_ascii=False).encode()
with zipfile.ZipFile(result, "x", zipfile.ZIP_DEFLATED) as a:
    for name, content in bodies.items():
        a.writestr(zipfile.ZipInfo(name), content, compress_type=zipfile.ZIP_DEFLATED)
with zipfile.ZipFile(result) as a:
    assert a.testzip() is None
    assert {name: sha(a.read(name)) for name in a.namelist()} == {name:sha(content) for name,content in bodies.items()}
print(json.dumps({"snapshot":manifest["snapshot"],"events":manifest["eventCount"],
                  "files":len(bases),"new":sum(value is None for value in bases.values()),"sha256":sha(result.read_bytes())}))
