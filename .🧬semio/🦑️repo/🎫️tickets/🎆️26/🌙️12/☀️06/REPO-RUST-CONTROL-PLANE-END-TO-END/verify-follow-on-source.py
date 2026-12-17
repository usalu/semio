"""🔏 Compare the selected source hashes with a physically retained release checkout."""
import hashlib
import json
from pathlib import Path
import sys

cut, expected, witnesses = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
assert cut.resolve(strict=True) == cut
assert json.loads((cut / ".snapshot.json").read_bytes())["digest"] == expected
observed = json.loads(witnesses.read_bytes())
indexed = {}
with (cut / ".snapshot.rows").open(encoding="utf-8") as lines:
    for line in lines:
        kind, name, *facts = line.rstrip("\n").split("\t", 3)
        if name in observed:
            assert name not in indexed
            indexed[name] = (kind, facts[0] if facts else None)
missing, changed, stale_index = [], [], []
for name, wanted in observed.items():
    path = cut / name
    row = indexed.get(name)
    if row is None or row[0] != "f" or not path.is_file() or path.is_symlink():
        missing.append(name)
        continue
    with path.open("rb") as stream:
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
    if wanted != actual:
        changed.append(name)
    if row[1] != actual:
        stale_index.append(name)
print(json.dumps({"selected":len(observed),"absent":missing,"liveDiffers":changed,"indexedDiffers":stale_index}, ensure_ascii=False))
raise SystemExit(1 if missing or changed or stale_index else 0)
