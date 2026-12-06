"""🧱 Compare portable fixed rebuild scope cases with independent SQLite evaluation."""
import json
from pathlib import Path
import sqlite3

root = Path.cwd()
fixture = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🧪️tests/scoped-parent.json"
corpus = json.loads(fixture.read_bytes())
with sqlite3.connect(":memory:") as database:
    for case in corpus["cases"]:
        wire = database.execute("select json_patch(?, ?)", [json.dumps(corpus["base"]), json.dumps(case["patch"])]).fetchone()[0]
        row = json.loads(wire)
        plan = row.get("plan") or {}
        normalized = [row.get(k) for k in ("id", "cpu", "jobs", "reservedMegabytes")]
        observed = [plan.get(k) for k in ("id", "cpu", "jobs", "memoryMegabytes")]
        result = normalized == observed and plan.get("version") == 1 and plan.get("fixedMegabytes") == 0
        result &= row.get("operation") == "command" and row.get("priority") == "interactive"
        result &= row.get("retainReservation") is True and row.get("quiet") is not True
        result &= row.get("rebuildScopeMode") == "fixed-retained" and row.get("rebuildScope") == normalized[0]
        result &= len(row.keys() & {"lentSinceMs", "handover", "holder", "rebuildBookedAtMs", "wantedMegabytes", "foreign"}) == 0
        assert result == case["recognized"], case["name"]
    charge_path = fixture.parents[3] / "📏️decision/💳️charge/🧪️tests/fixed-scope.json"
    cases = json.loads(charge_path.read_bytes())
    for case in cases:
        paid = case["observedMiB"]
        assert database.execute("select max(768, ?), max(768 - ?, 0)", [paid, paid]).fetchone() == (
            case["committedMiB"], case["unrealizedMiB"]
        ), case["case"]
print(f"{len(corpus['cases'])} scope authority and {len(cases)} full-charge cases independently checked")
