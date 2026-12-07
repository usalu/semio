import hashlib
import json
import sys


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def name(scope, root, sha256):
    return digest(scope)[:16] + "." + digest(root)[:20] + "." + sha256 + ".receipt.json"


fixture = json.load(open(sys.argv[1], encoding="utf-8"))
scope = fixture["scope"]
written = [name(scope, row["root"], receipt["sha256"]) for row in fixture["consumers"] for receipt in row["receipts"]]
newest = [name(scope, row["root"], min(row["receipts"], key=lambda receipt: receipt["ageSeconds"])["sha256"]) for row in fixture["consumers"]]
foreign = fixture["foreign"]
grace = fixture["graceMilliseconds"] / 1000
aged = [name(scope, row["root"], receipt["sha256"]) for row in fixture["consumers"] for receipt in row["receipts"] if receipt["ageSeconds"] >= grace]
superseded = [item for item in written if item not in newest]
print(json.dumps({"written": written, "foreign": name(foreign["scope"], foreign["root"], foreign["sha256"]), "newest": sorted(newest), "superseded": sorted(superseded), "agedSuperseded": sorted(item for item in superseded if item in aged)}))
