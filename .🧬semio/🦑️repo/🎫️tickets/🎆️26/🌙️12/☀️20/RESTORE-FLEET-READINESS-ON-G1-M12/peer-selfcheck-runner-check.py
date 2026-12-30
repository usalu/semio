import json
import sys
from pathlib import Path

here = Path(__file__).parent
root = Path(sys.argv[1]).resolve(strict=True)
if root.parent != (here / "🗑️generated").resolve(strict=True) or not root.name.startswith("peer-selfcheck-runner-"):
    raise SystemExit("scratch directory required")
actual = json.loads((root / "results.json").read_text())
cases = json.loads((here / "peer-selfcheck-runner.cases.json").read_text())
assert actual["synthetic"] is True
for case, row in zip(cases, actual["results"], strict=True):
    assert (row["mode"], row["status"]) == (case["mode"], case["status"])
    assert 0 <= row["elapsed"] < 3000
print(json.dumps({"cases": len(cases), "independentResultCheck": True, "synthetic": True}))
