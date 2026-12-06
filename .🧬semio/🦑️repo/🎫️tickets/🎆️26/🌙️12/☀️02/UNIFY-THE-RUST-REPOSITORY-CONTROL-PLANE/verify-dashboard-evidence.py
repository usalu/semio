"""🔏️ Check exact dashboard evidence identities against held physical subjects."""
from hashlib import file_digest
import json
from pathlib import Path
import sys

def accepted(row):
    return (bool(row["receiptSession"]) and row["receiptSession"] == row["evidenceSession"]
            and row["receiptCode"] == row["evidenceExit"] == 0
            and all(row["expected" + name] == row["actual" + name] for name in ("Binary", "Driver", "Dashboard")))

def digest(path):
    path = Path(path)
    if path.is_symlink() or not path.is_file():
        raise ValueError("Physical evidence subject required")
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()

def verify(evidence, receipt, subjects):
    evidence = json.loads(Path(evidence).read_bytes())
    receipt = json.loads(Path(receipt).read_bytes())
    row = {"receiptSession":receipt["session"], "evidenceSession":evidence["session"], "receiptCode":receipt["code"], "evidenceExit":evidence["exit"]}
    for name, key in (("Binary", "subject"), ("Driver", "driver"), ("Dashboard", "dashboard")):
        row["expected" + name] = evidence[key]["binaryDigest"] if name == "Binary" else evidence[key]
        row["actual" + name] = digest(subjects[name])
    if receipt.get("status") != "exited" or not accepted(row):
        raise ValueError("Dashboard terminal receipt and held subjects differ")
    return row

if __name__ == "__main__":
    if len(sys.argv) != 6:
        raise SystemExit("usage: evidence receipt repo driver dashboard")
    print(json.dumps(verify(sys.argv[1], sys.argv[2], dict(zip(("Binary","Driver","Dashboard"), sys.argv[3:])))))
