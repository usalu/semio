import json
import sqlite3
import sys
from pathlib import Path

here = Path(__file__).parent
result = Path(sys.argv[1]).resolve(strict=True)
if result.parent != (here / "🗑️generated").resolve(strict=True) or not result.name.startswith("accepted-bootstrap-seam-"):
    raise SystemExit("scratch result required")
actual = json.loads(result.read_text())
expected = json.loads((here / "accepted-bootstrap-seam.cases.json").read_text())
assert actual["synthetic"] is True and actual["productionAuthority"] is False
db = sqlite3.connect(":memory:")
for case, observed in zip(expected, actual["results"], strict=True):
    stage, engine = db.execute("select case when ? in ('current','engine') then 'staged' else 'refused' end, case when ? = 'current' then 1 else 0 end", (case["mode"], case["mode"])).fetchone()
    assert observed == {"name": case["name"], "mode": case["mode"], "stage": stage, "engine": bool(engine)}
    assert stage == case["stage"] and bool(engine) == case["engine"]
print(json.dumps({"cases": len(expected), "sqliteMatchesActual": True, "synthetic": True}))
