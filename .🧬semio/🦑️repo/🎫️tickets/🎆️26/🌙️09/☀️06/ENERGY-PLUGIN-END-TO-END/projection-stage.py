from pathlib import Path
from hashlib import sha256
from difflib import unified_diff
from runpy import run_path
import json
ticket = Path(__file__).parent
data = run_path(str(ticket / "projection-patch.py"))
base, updated = data["original"], data["new"]
stage = ticket / "🗑️generated/projection"
stage.mkdir(parents=True, exist_ok=True)
fixture = (ticket / "projection-fixture.json").read_text()
parts, files = [], []
for path, before in base.items():
    after = updated[path]
    if path == data["tests"]:
        needle = 'include_str!("../🧫️fixtures/projection.json")'
        assert after.count(needle) == 1 and '"#' not in fixture
        after = after.replace(needle, 'r#"' + fixture + '"#')
    section = list(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile="a/"+str(path), tofile="b/"+str(path)))
    assert section
    parts.extend(["diff --git a/"+str(path)+" b/"+str(path)+"\n", *section])
    files.append({"path":str(path),"pre":sha256(before.encode()).hexdigest(),"post":sha256(after.encode()).hexdigest()})
patch = "".join(parts).encode()
(stage / "projection.patch").write_bytes(patch)
(stage / "patch-stage.json").write_text(json.dumps({"version":1,"lane":"projection","patch":"projection.patch","patchSha256":sha256(patch).hexdigest(),"files":files},indent=2,ensure_ascii=False)+"\n")
print("patch", sha256(patch).hexdigest(), "files", len(files))
