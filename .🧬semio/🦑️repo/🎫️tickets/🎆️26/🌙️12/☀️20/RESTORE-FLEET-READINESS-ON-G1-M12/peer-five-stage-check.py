import hashlib
import json
import sys
from pathlib import Path

here = Path(__file__).parent
root = Path(sys.argv[1]).resolve(strict=True)
if root.parent != (here / "🗑️generated").resolve(strict=True) or not root.name.startswith("peer-five-stage-"):
    raise SystemExit("scratch directory required")
results = json.loads((root / "results.json").read_text())
cases = json.loads((here / "peer-five-stage.cases.json").read_text())
assert results["synthetic"] is True and results["productionAuthority"] is False
old = results["old"].encode()
for index, (case, actual) in enumerate(zip(cases, results["results"], strict=True)):
    assert (actual["mode"], actual["stage"], actual["selected"]) == (case["mode"], case["stage"], case["selected"])
    native = root / f"case-{index}" / "native"
    target = native / "repo"
    assert target.stat().st_ino == actual["targetInode"]
    if case["stage"] == "refused":
        assert target.read_bytes() == old and actual["oldInode"] == actual["targetInode"]
    else:
        assert hashlib.sha256(target.read_bytes()).hexdigest() == results["binary"]
        assert len(actual["saved"]) == 1
        assert (native / actual["saved"][0] / "custody" / "target.old.bytes").read_bytes() == old
print(json.dumps({"cases": len(cases), "physicalPreimagesVerified": True, "synthetic": True}))
