"""Materialize the verified Pack source stage in repository stage-run format."""
from hashlib import sha256
from pathlib import Path
import json
import sys

ticket = Path(sys.argv[1])
generated = ticket / "🗑️generated"
source = generated / "pd"
split = generated / "pack-receiving"
target = generated / "pr"
manifest = json.loads((source / "stage.json").read_text())
assert not manifest["deletes"]
bases = manifest["bases"]
staged = {}
for path, digest in bases.items():
    file = Path(path)
    assert (sha256(file.read_bytes()).hexdigest() if file.exists() else None) == digest, f"source changed: {path}"
    staged[path] = (source / "tree" / path).read_bytes()
for path, record in json.loads((split / "paths.json").read_text()).items():
    file = Path(path)
    current = file.read_bytes() if file.exists() else None
    candidate = staged.get(path, current)
    assert (sha256(candidate).hexdigest() if candidate is not None else None) == record["base"], f"stage changed: {path}"
    data = (split / record["candidate"]).read_bytes()
    assert sha256(data).hexdigest() == record["candidate"]
    bases[path] = sha256(current).hexdigest() if current is not None else None
    staged[path] = data
for path, data in staged.items():
    file = target / "tree" / path
    assert len(str(file.resolve()).encode("utf-16-le")) // 2 <= 256, path
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_bytes(data)
assert len(staged) == len(bases)
manifest.update(id="pr", title="Separate Pack Receiving and Compact Span Custody")
(target / "stage.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
print(f"{len(staged)} checked input paths in Pack source stage; lock deltas preserved separately")
