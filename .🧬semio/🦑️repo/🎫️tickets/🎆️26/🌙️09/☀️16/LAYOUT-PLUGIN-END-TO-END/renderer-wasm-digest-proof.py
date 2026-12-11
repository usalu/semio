"""🧪 Produces binary hash witnesses with Python hashlib."""
import hashlib
import json
from pathlib import Path
import sys

fixture = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
folder = Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
hashes = {}
for row in fixture["cases"]:
    data = bytes.fromhex(row["hex"]) * row["repeat"]
    (folder / row["id"]).write_bytes(data)
    hashes[row["id"]] = hashlib.sha256(data).hexdigest()
(folder / "hashes.json").write_text(json.dumps(hashes), encoding="utf-8")
