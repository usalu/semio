import hashlib
import json
from pathlib import Path
row = json.loads(Path(__file__).with_name("run-pins.json").read_text())
values = list(row["outputs"].values()) + [row["stdout"], row["stderr"]]
digests = [hashlib.sha256(v.encode()).hexdigest() for v in values]
assert row["states"] == ["available", "down"] and len(set(digests)) == 3
print("run pin fixture oracle passed")
