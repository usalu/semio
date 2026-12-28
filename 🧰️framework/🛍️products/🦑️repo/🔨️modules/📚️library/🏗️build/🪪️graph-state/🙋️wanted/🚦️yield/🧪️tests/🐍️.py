"""🧪️ Oracle of ./🔣️.json: the yield decision, the landing announcements and the stuck-failure delay, computed independently with the standard library; `python3 <this file>` exits 0 when every expectation holds."""

import json
import pathlib
import sys

here = pathlib.Path(__file__).parent
cases = json.loads((here / "🔣️.json").read_text("utf-8"))
schema = json.loads((here.parent.parent / "🧬️schema" / "🔣️.json").read_text("utf-8"))["definitions"]
server = schema["Server"]["const"]
policy = server["refreshYield"]
failed = []

for case in cases["yield"]:
    waited = max([row["waitedMilliseconds"] for row in case["waiters"] if row["priority"] == "interactive" and not row.get("elastic") and not row.get("quiet")], default=0)
    old = waited >= policy["interactiveWaitMilliseconds"] and case["ranMilliseconds"] >= policy["interactiveRunMinimumMilliseconds"]
    verdict = "landing" if case["landing"] else "interactive" if old else None
    if verdict != case["expected"]:
        failed.append(case["name"])

for case in cases["markers"]:
    if any(row["expiresMs"] > cases["nowMs"] for row in case["files"].values()) != case["expected"]:
        failed.append(case["name"])

for case in cases["backoff"]:
    before = case["previous"]
    same = before is not None and before["reason"] == case["cause"]
    failures = before["failures"] + 1 if same else 1
    row = server["refreshBackoff"][case["cause"]]
    delay = min(row["maximumMilliseconds"], row["initialMilliseconds"] * row["factorBasisPoints"] ** (failures - 1) // 10000 ** (failures - 1))
    stuck = same and before["inputs"] == case["inputs"] and case["reached"] <= before["reached"]
    if stuck:
        delay = max(delay, server["refreshUnchangedHoldMilliseconds"])
    if (stuck, delay) != (case["stuck"], case["delayMilliseconds"]):
        failed.append(case["name"])

for language in ("en", "de"):
    failed += [f"{language}:{key}" for key in cases["texts"] if not schema["Texts"]["const"][language].get(key)]

print("failed:", failed) if failed else print("ok")
sys.exit(1 if failed else 0)
