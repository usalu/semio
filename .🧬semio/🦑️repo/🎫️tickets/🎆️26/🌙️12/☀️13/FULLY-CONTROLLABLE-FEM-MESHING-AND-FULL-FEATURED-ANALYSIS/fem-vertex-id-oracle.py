import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🧪️tests/🧫️fixtures/🪪️entity-id/🔣️.json"
rows = json.loads(fixture.read_text(encoding="utf-8"))["rows"]
for row in rows:
    fields = [row["documentId"], row["authoringSeed"], row["localKey"]]
    preimage = b"".join(str(len(field.encode("utf-8"))).encode("ascii") + b":" + field.encode("utf-8") for field in fields)
    actual = row["prefix"] + "-" + hashlib.sha256(preimage).hexdigest()[:16]
    assert actual == row["expected"], row["name"]
assert {row["name"] for row in rows}.issuperset({"vertex-birth", "vertex-unicode"})
print(f"PASS independent hashlib authoring oracle: {len(rows)} vectors")
