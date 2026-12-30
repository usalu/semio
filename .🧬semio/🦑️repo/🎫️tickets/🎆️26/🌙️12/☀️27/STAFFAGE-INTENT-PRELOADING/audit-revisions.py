"""🔍️ Find catalog assets whose current revision has no retained validation proof."""
import hashlib
from pathlib import Path
import sys

catalog, proofs = map(Path, sys.argv[1:])
for asset in sorted(catalog.glob("*/*/🔣️.json")):
    with asset.open(encoding="utf-8", newline="") as stream:
        raw = stream.read().replace("\r\n", "\n")
    if '"asset"' not in raw[:500]:
        continue
    revision = "sha256:" + hashlib.sha256(raw.encode()).hexdigest()
    proof = hashlib.sha256((revision + "[]").encode()).hexdigest()
    if not (proofs / proof).is_file():
        print(asset)
