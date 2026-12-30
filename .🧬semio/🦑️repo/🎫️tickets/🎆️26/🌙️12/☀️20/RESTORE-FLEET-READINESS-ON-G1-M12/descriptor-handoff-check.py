import hashlib
import json
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve(strict=True)
allowed = (Path(__file__).parent / "🗑️generated").resolve(strict=True)
if root.parent != allowed or not root.name.startswith("descriptor-handoff-"):
    raise SystemExit("scratch directory required")
expected = hashlib.sha256(b"verified executable bytes\n").hexdigest()
foreign = hashlib.sha256(b"other candidate bytes\n").hexdigest()
rows = json.loads((Path(__file__).parent / "descriptor-handoff.cases.json").read_text())
for index, row in enumerate(rows):
    case = root / str(index)
    digest = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    if row["interference"] in ("replace-before-final", "replace-after-final"):
        assert digest(case / "candidate") == foreign
        assert digest(case / "old") == expected
    elif row["interference"] == "modify-before-final":
        assert digest(case / "candidate") == foreign
    else:
        assert digest(case / "candidate") == expected
print(json.dumps({"cases": len(rows), "physical_bytes_verified": True, "expected": expected, "foreign": foreign}))
