import json
import sqlite3
import sys
from pathlib import Path

here = Path(__file__).parent
root = Path(sys.argv[1]).resolve(strict=True)
if root.parent != (here / "🗑️generated").resolve(strict=True) or not root.name.startswith("accepted-crash-"):
    raise SystemExit("scratch directory required")
cases = json.loads((here / "accepted-crash.cases.json").read_text())
results = json.loads((root / "reopened.json").read_text())
assert results["synthetic"] is True
for index, case in enumerate(cases):
    db = sqlite3.connect((root / str(index) / "state.sqlite").as_uri() + "?mode=ro", uri=True)
    current = db.execute("SELECT digest,revision FROM current").fetchall()
    claims = db.execute("SELECT digest,used FROM claims").fetchall()
    assert current == ([(results["digest"], 1)] if case["current"] else [])
    assert claims == [(results["digest"], case["claimUsed"])]
    assert results["outcomes"][index] == {"point": case["point"], "current": case["current"], "resume": case["resume"], "newReplay": False}
print(json.dumps({"cases": len(cases), "independentSqlite": True, "signedResume": True, "synthetic": True}))
