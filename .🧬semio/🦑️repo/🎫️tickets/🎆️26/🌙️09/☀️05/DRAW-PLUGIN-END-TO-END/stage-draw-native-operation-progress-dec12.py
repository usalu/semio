from hashlib import sha256
from pathlib import Path
import json

source = Path(".cache/dprogress")
captured = json.loads((source / "manifest.json").read_text())
path = Path(captured["path"])
before = path.read_bytes()
after = (source / "play.rs").read_bytes()
assert sha256(before).hexdigest() == captured["baseSha256"]
assert sha256(after).hexdigest() == captured["resultSha256"]
stage = Path(".cache/dpg")
stage.mkdir()
target = stage / "tree" / path
assert len(str(target.resolve()).encode("utf-16-le")) // 2 <= 256
assert path.read_bytes() == before
target.parent.mkdir(parents=True)
target.write_bytes(after)
manifest = {"version":1,"id":"draw-native-operation-progress","lane":"agent","title":"Draw Native Operation Progress","bases":{str(path):captured["baseSha256"]},"deletes":[]}
(stage / "stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
print(json.dumps(manifest,ensure_ascii=False))
