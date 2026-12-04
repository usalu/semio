from pathlib import Path
import hashlib
import json

ticket = Path(__file__).resolve().parent
directory = ticket / "🗑️generated" / "native-receipt-probe"
token = "65ec96bf3b5a85236c7fe29a84440e18"
outcome = json.loads((directory / "outcome.json").read_text(encoding="utf-8"))
if outcome != {"exit": 0, "timedOut": False}:
    raise SystemExit("The owned Cargo run did not exit successfully")
result_bytes = (directory / "result.json").read_bytes()
result = json.loads(result_bytes)
terminal = json.loads((directory / ("snapshot-terminal-" + token + ".json")).read_text(encoding="utf-8"))
if terminal["token"] != token or terminal["resultSha256"] != hashlib.sha256(result_bytes).hexdigest():
    raise SystemExit("Terminal envelope does not bind this result")
if result["status"] != "passed" or len(result["files"]) != 1:
    raise SystemExit("Expected one successful local test file")
rows = []
for item in result["files"]:
    if item["mode"] != "cargo" or item["status"] != "passed" or item.get("ranOn") or item.get("shared") or item.get("pass", 0) <= 0 or item.get("fail") != 0:
        raise SystemExit("Test did not execute as an unshared local passing Cargo route")
    reference = item["provisionalCargoReceipt"]
    if reference["token"] != token:
        raise SystemExit("Cargo receipt token differs")
    name = reference["name"]
    if name != "cargo-provisional-" + token + "-" + reference["sha256"][:12] + ".json":
        raise SystemExit("Cargo receipt name differs")
    data = (directory / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != reference["sha256"]:
        raise SystemExit("Cargo receipt content differs")
    receipt = json.loads(data)
    if receipt.get("schema") != "semio.cargo.provenance-receipt/v1" or receipt.get("command") != "cargo" or receipt.get("status") != 0 or receipt.get("cancelled") or not receipt.get("units"):
        raise SystemExit("Cargo receipt is not a successful completed invocation")
    rows.append([item["file"], name, reference["sha256"]])
rows.sort(key=lambda row: row[0].encode("utf-8"))
digest = hashlib.sha256(json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode("utf-8")).hexdigest()
if terminal["receiptsDigest"] != digest or terminal["receiptCount"] != len(rows):
    raise SystemExit("Terminal envelope does not bind the exact receipt set")
print(json.dumps({"verified": True, "token": token, "snapshotDigest": terminal["snapshotDigest"], "receipts": len(rows), "passes": result["files"][0]["pass"]}))
