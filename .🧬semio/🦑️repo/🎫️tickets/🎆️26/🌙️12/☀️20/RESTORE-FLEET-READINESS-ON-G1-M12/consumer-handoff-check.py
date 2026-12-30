import hashlib
import json
import sys
from pathlib import Path

here = Path(__file__).parent
root = Path(sys.argv[1]).resolve(strict=True)
if root.parent != (here / "🗑️generated").resolve(strict=True) or not root.name.startswith("consumer-handoff-"):
    raise SystemExit("scratch directory required")
result = json.loads((root / "results.json").read_text())
cases = json.loads((here / "consumer-handoff.cases.json").read_text())
assert result["synthetic"] is True and result["productionAuthority"] is False
for index, (case, observed) in enumerate(zip(cases, result["outcomes"], strict=True)):
    assert (observed["mode"], observed["accepted"]) == (case["mode"], case["accepted"])
    folder = root / f"case-{index}"
    assert hashlib.sha256((folder / "original").read_bytes()).hexdigest() == result["binary"]
    if observed["accepted"]:
        measured = folder / ("old" if case["mode"] == "replace" else "candidate")
        stat = measured.stat()
        assert observed["digest"] == hashlib.sha256(measured.read_bytes()).hexdigest() == result["binary"]
        assert observed["device"] == str(stat.st_dev) and observed["inode"] == str(stat.st_ino)
    if case["mode"] in ("replace", "mutate"):
        assert hashlib.sha256((folder / "candidate").read_bytes()).hexdigest() == result["foreign"]
print(json.dumps({"cases": len(cases), "independentDescriptorReceipts": True, "synthetic": True}))
