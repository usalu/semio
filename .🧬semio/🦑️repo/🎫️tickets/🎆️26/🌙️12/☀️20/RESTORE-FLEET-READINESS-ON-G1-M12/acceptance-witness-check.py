import hashlib
import json
import sqlite3
import sys
from pathlib import Path

here = Path(__file__).parent
root = Path(sys.argv[1]).resolve(strict=True)
if root.parent != (here / "🗑️generated").resolve(strict=True) or not root.name.startswith("accepted-witness-"):
    raise SystemExit("scratch directory required")
results = json.loads((root / "results.json").read_text())
cases = json.loads((here / "acceptance-witness.cases.json").read_text())
assert results["synthetic"] is True and results["productionAuthority"] is False
assert results["observations"] == [{"mode": row["mode"], "accepted": row["accepted"]} for row in cases]
assert hashlib.sha256((root / "state.sqlite").read_bytes()).digest() == hashlib.sha256((root / "old.sqlite").read_bytes()).digest()
for name, expected in (("state.sqlite", results["first"]), ("old.sqlite", results["first"]), ("latest.sqlite", results["second"])):
    db = sqlite3.connect((root / name).as_uri() + "?mode=ro", uri=True)
    row = db.execute("SELECT revision,digest,grp,authority,origin,ownerGeneration FROM current").fetchone()
    assert row == (expected["revision"], expected["digest"], expected["group"], expected["authority"], expected["origin"], expected["ownerGeneration"])
assert results["old"]["revision"] == 1 and results["current"]["revision"] == 2
assert results["old"]["digest"] != results["current"]["digest"] == results["pin"]["digest"]
print(json.dumps({"cases": len(cases), "physicalRollbackMatched": True, "independentSqlite": True, "synthetic": True}))
