"""🧷 Carry the point-editing stage into the guarded browser source inventory."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZipFile

generated = Path(__file__).parent / "🗑️generated"
source = generated / "draw-browser-editor-source-selection-dec13.json"
stage = generated / "draw-editor-point-selection-integrated-dec13.zip"
lineage = generated / "editor-point-lineage-peer-dec13.zip"
def digest(data):
    return sha256(data).hexdigest()

assert digest(source.read_bytes()) == "17962774d88ce51fea931e87a70a983fd3145865fdd8bcd837a4b8943f37a04d"
assert digest(stage.read_bytes()) == "e6d7a122019411fc1ff3a01de0cf6ab1fcd1fcbe949f8058179e86119b323da5"
assert digest(lineage.read_bytes()) == "11c62cd8079928bd6044c62042a1e7326ba6210d2459ff25defeaf41c50672da"
result = json.loads(source.read_text())
prior = "draw-editor-mounted-peer-dec13.zip"
expected_changes = []
with ZipFile(stage) as archive:
    guards = json.loads(archive.read("stage.json"))["bases"]
    for row in result["selected_stages"]:
        if row["archive"] != prior:
            continue
        path = row["path"]
        assert row["base"] == guards[path]
        body = archive.read(row["member"])
        sha = digest(body)
        if sha != row["sha256"]:
            expected_changes.append(path)
            row.update(sha256=sha, bytes=len(body))
        row["archive"] = stage.name
assert len(expected_changes)==1 and expected_changes[0].endswith("/🖼️canvas/🦀️.rs")
result["inputs"].pop(prior)
result["inputs"][stage.name]=digest(stage.read_bytes())
result["inputs"][lineage.name]=digest(lineage.read_bytes())
with ZipFile(lineage) as archive:
    meta=json.loads(archive.read("manifest.json"))
    for path, digest_live in meta["live"].items():
        if path in expected_changes:
            continue
        version=meta["entries"][path]
        assert version["sha256"] == digest_live
        assert not any(row["path"] == path for row in meta["matches"])
        member="peer/"+digest_live
        data=archive.read(member)
        assert digest(data)==digest_live
        result["captured_peer_prerequisites"].append(dict(
            path=path, archive=lineage.name, member=member, sha256=digest_live,
            captured_local_sha256=digest_live, bytes=len(data),
        ))
assert len(result["captured_peer_prerequisites"])==6
paths={row["path"]:row["base"] for row in result["selected_stages"]}
paths.update((r["path"],r["sha256"]) for r in result["captured_peer_prerequisites"])
assert len(paths)==40
for row in result["unresolved_editor_diagnostic"]:
    if row["path"] in expected_changes:
        changed, = [change for change in result["selected_stages"] if change["path"]==row["path"]]
        row["overlap"]="identical" if changed["sha256"]==row["sha256"] else "different"
out = generated / "draw-browser-point-editing-selection-dec13.json"
out.write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n")
scope=generated / "draw-browser-point-editing-guard-scope-dec13.json"
scope.write_text(json.dumps({"snapshot":meta["snapshot"],"paths":sorted(paths)},ensure_ascii=False))
print(json.dumps({"selection":digest(out.read_bytes()),"guard":expected_changes[0],"paths":len(paths)}))
