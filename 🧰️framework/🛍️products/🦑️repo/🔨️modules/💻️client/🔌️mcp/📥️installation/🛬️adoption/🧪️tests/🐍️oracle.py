"""🐍️ Oracle of the adoption rule with the standard library only: of the promoted records that are not withdrawn, newest first (publication time, then sha256), the first published by the server of the worker's group with release members, a binding receipt, readable inputs of the receipt's source cut and the digest of the worker's tree is adopted, else the worker builds for the reason of the newest one; the same rows the TypeScript test plays."""
import json, pathlib

HERE = pathlib.Path(__file__).parent
fixture = json.loads((HERE / "🔣️.json").read_text())
reasons = json.loads((HERE.parent / "🧬️schema" / "🔣️.json").read_text())["definitions"]["Reason"]["enum"]

def refusal(row):
    if not row["trusted"]:
        return "untrustedPublisher"
    if not row["release"]:
        return "noRelease"
    if row["receiptSource"] is None:
        return "receiptRefused"
    if row["inputs"] is None:
        return "inputsUnreadable"
    if row["inputs"]["source"] != row["receiptSource"]:
        return "sourceMismatch"
    return None if row["tree"] == row["inputs"]["digest"] else "treeDiffers"

def verdict(records):
    eligible = sorted((row for row in records if row["promoted"] and not row["withdrawn"]), key=lambda row: (-row["publishedAtMs"], row["sha256"]))
    first = None
    for row in eligible:
        reason = refusal(row)
        if reason is None:
            return {"action": "adopt", "sha256": row["sha256"], "reason": None}
        first = first or reason
    return {"action": "build", "sha256": None, "reason": first or "noPromoted"}

for case in fixture["cases"]:
    assert verdict(case["records"]) == case["expect"], case["name"]
    assert case["expect"]["reason"] is None or case["expect"]["reason"] in reasons, case["name"]
def green(case):
    if case["publisher"] != case["server"]:
        return "untrustedPublisher"
    withdrawn = any(row["sha256"] == case["binary"] and row["publisher"] == case["server"] and row["withdrawn"] for row in case["records"])
    return "withdrawn" if withdrawn else None

for case in fixture["green"]:
    assert green(case) == case["expect"], case["name"]
    assert case["expect"] is None or case["expect"] in reasons, case["name"]
print("native adoption oracle: all vectors agree")
