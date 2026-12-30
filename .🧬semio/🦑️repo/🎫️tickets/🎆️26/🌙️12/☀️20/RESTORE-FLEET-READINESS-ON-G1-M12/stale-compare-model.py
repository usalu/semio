import hashlib
import json
import sqlite3
from pathlib import Path

here = Path(__file__).parent
root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
pins = {
    "🔬️engine-compare/🦀️.rs": "3c76f7f671f42353c65fa0f61079df5789946a0ece9025aec717b30539fef397",
    "🔁️replica/⚙️engine/🦀️.rs": "e9490e0912ebbb03a818730c26ab430c4666940e020c4ef2824d79388a94598b",
    "🔄️engine-refresh/🔬️compare/🦀️.rs": "34413186ac5bf2f138a7a0df685b71b4b6a52b0485e8d50471b55096c46c9082",
}
for path, digest in pins.items():
    assert hashlib.sha256(next(root.rglob(path)).read_bytes()).hexdigest() == digest

rows = json.loads((here / "stale-compare.cases.json").read_text())
db = sqlite3.connect(":memory:")
for case in rows:
    marker, memory, saved = case["marker"], case["memory"], case["saved"]
    legacy = True if marker is None else case["memoryDone"] if memory == marker else case["savedDone"] if saved == marker else False
    oracle = db.execute("select case when ? is null then 1 when ? = ? then ? when ? = ? then ? else 0 end", (marker, marker, memory, case["memoryDone"], marker, saved, case["savedDone"])).fetchone()[0]
    assert legacy == bool(oracle) == case["legacyDone"], case["name"]
    assert case["freshProof"] is False
print(json.dumps({"cases": len(rows), "sourcePinsMatched": len(pins), "independentSqlite": True, "freshProofs": 0}))
