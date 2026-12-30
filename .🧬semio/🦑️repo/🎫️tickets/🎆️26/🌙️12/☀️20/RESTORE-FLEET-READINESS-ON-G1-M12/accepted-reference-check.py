import hashlib
import json
import sqlite3
import sys
from pathlib import Path

here = Path(__file__).parent
root = Path(sys.argv[1]).resolve(strict=True)
if root.parent != (here / "🗑️generated").resolve(strict=True) or not root.name.startswith("accepted-ref-"):
    raise SystemExit("scratch directory required")
result = json.loads((root / "results.json").read_text())
child = json.loads((root / "child.json").read_text())
cases = json.loads((here / "accepted-reference.cases.json").read_text())
assert result["synthetic"] is True and result["productionAuthority"] is False and child["synthetic"] is True
assert [(x["mode"], x["accepted"]) for x in result["results"]] == [(x["mode"], x["accepted"]) for x in cases]
assert child["previous"] == result["second"] and child["staleRefused"] is True
db = sqlite3.connect((root / "state.sqlite.held").as_uri() + "?mode=ro", uri=True)
db.row_factory = sqlite3.Row
current = dict(db.execute("SELECT revision,digest,grp,authority,authorityKey,origin,ownerGeneration,rosterEpoch,nonce,replayKey,expires FROM current").fetchone())
current["group"] = current.pop("grp")
racers = [json.loads((root / f"race-{digit}.json").read_text()) for digit in ("3", "4")]
winners = [row for row in racers if row["accepted"]]
assert len(winners) == 1 and all(row["synthetic"] for row in racers)
assert current == winners[0]["next"] and current["revision"] == 4
for row in (result["first"], result["second"], child["next"], current):
    replay = hashlib.sha256(json.dumps([row["group"], row["authority"], row["origin"], row["rosterEpoch"], row["nonce"]], separators=(",", ":")).encode()).hexdigest()
    assert replay == row["replayKey"]
    claim = db.execute("SELECT digest,expires,used FROM claims WHERE key=?", (replay,)).fetchone()
    assert tuple(claim) == (row["digest"], row["expires"], 1)
assert db.execute("SELECT count(*) FROM claims").fetchone()[0] == 5
assert db.execute("SELECT count(*) FROM claims WHERE used=0").fetchone()[0] == 1
assert (root / "state.sqlite").read_text() == "foreign database"
print(json.dumps({"cases": len(cases), "revision": 4, "claims": 5, "concurrentWinners": len(winners), "separateProcessPersistence": True, "synthetic": True}))
