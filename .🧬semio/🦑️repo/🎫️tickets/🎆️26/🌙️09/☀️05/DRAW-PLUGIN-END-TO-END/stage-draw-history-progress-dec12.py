from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import json

root = Path.cwd()
source = Path(".cache/history-progress-stage")
rows = json.loads((source / "manifest.json").read_text())["files"]
stage = Path(".cache/dh1")
stage.mkdir()
manifest = {"version":1,"id":"draw-history-progress-hot-path","lane":"agent","title":"Draw History Progress Hot Path","bases":{},"deletes":[]}
lines = []
for row in rows:
    path = Path(row["source"]).relative_to(root)
    current = path.read_bytes()
    proposed = Path(row["staged"]).read_bytes()
    assert sha256(current).hexdigest() == row["baseSha256"] and sha256(proposed).hexdigest() == row["stagedSha256"]
    assert path.read_bytes() == current
    target = stage / "tree" / path
    assert len(str(target.resolve()).encode("utf-16-le")) // 2 <= 256
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(proposed)
    manifest["bases"][str(path)] = row["baseSha256"]
    lines.extend(unified_diff(current.decode().splitlines(True),proposed.decode().splitlines(True),f"a/{path}",f"b/{path}"))
(stage / "stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
with (Path(__file__).parent / "draw-history-progress-hot-path.DRAFT.patch").open("x") as stream: stream.writelines(lines)
print(json.dumps(manifest,ensure_ascii=False))
