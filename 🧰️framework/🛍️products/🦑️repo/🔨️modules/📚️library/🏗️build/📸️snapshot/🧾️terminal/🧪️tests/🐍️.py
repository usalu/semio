import hashlib
import json
import sys
with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
cases = {row["id"]: row["mode"] == "root" and row["consistent"] and row["verdict"] == "valid" and row["exit"] == 0 and row["sameToken"] and row["sameDigest"] for row in fixture["cases"]}
token = "a" * 32
digest = "b" * 64
rows = [["test.rs", "cargo-provisional-" + token + "-" + digest[:12] + ".json", digest]]
receipts = hashlib.sha256(json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
print(json.dumps({"cases": cases, "receipts": receipts}, separators=(",", ":")))
